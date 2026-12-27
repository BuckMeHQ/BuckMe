use std::net::SocketAddr;
use std::sync::Arc;

use anyhow::Result;
use buckme_customer::interface;
use clap::Parser;
use sqlx::postgres::PgPoolOptions;

use buckme_common::{init_tracing, retry, shutdown_signal};

use buckme_customer::application::customer::CustomerService;
use buckme_customer::infrastructure::postgres::{self, PgCustomerRepository};
use buckme_customer::infrastructure::rabbitmq::AmqpCustomerEvents;

#[derive(Debug, Parser)]
#[command(version, about)]
struct Config {
    #[arg(long, env = "AMQP_URL", hide_env_values = true)]
    amqp_url: String,
    #[arg(long, env = "GRPC_ADDR")]
    grpc_addr: SocketAddr,
    #[arg(long, env = "HTTP_ADDR")]
    http_addr: SocketAddr,
    #[arg(long, env = "DATABASE_URL")]
    database_url: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let _tracing = init_tracing("customer-service");
    let config = Config::parse();
    let pool = retry("postgres", 30, || {
        PgPoolOptions::new()
            .max_connections(5)
            .connect(&config.database_url)
    })
    .await?;

    postgres::migrate(&pool).await?;

    let connection = buckme_messaging::connect(&config.amqp_url).await?;
    let events = buckme_messaging::channel(&connection).await?;
    let service = Arc::new(CustomerService::new(
        PgCustomerRepository::new(pool),
        AmqpCustomerEvents::new(events),
    ));
    let app = interface::http::router::router(service.clone());
    let listener = tokio::net::TcpListener::bind(config.http_addr).await?;

    tracing::info!(http_addr=%config.http_addr, grpc_addr=%config.grpc_addr, "Customer server is listening");

    let http = async {
        axum::serve(listener, app)
            .with_graceful_shutdown(shutdown_signal())
            .await
            .map_err(anyhow::Error::from)
    };

    let grpc = async {
        tonic::transport::Server::builder()
            .add_service(interface::grpc::server(service))
            .serve_with_shutdown(config.grpc_addr, shutdown_signal())
            .await
            .map_err(anyhow::Error::from)
    };

    tokio::try_join!(http, grpc)?;
    Ok(())
}
