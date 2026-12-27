// mod application;
// mod domain;
// mod infrastructure;
// mod interface;

use std::net::SocketAddr;
use std::sync::Arc;

use anyhow::Result;
use clap::Parser;
use sqlx::postgres::PgPoolOptions;

use buckme_common::{env_or, env_required, init_tracing, retry, shutdown_signal};
//
// use crate::application::customers::CustomerService;
// use crate::infrastructure::event_publisher::AmqpCustomerEvents;
// use crate::infrastructure::postgres::{self, PgCustomerRepository};

#[derive(Debug, Parser)]
#[command(version, about)]
struct Config {
    #[arg(long, env = "AMQP_URL", hide_env_values = true)]
    amqp_url: String,
    #[arg(long, env = "GRPC_ADDR", default_value = "0.0.0.0:50051")]
    grpc_addr: SocketAddr,
    #[arg(long, env = "HTTP_ADDR", default_value = "0.0.0.0:8081")]
    http_addr: SocketAddr,
}

#[tokio::main]
async fn main() -> Result<()> {
    let _tracing = init_tracing("customer-service");
    let config = Config::parse();
    // let pool = retry("postgres", 30, || {
    //     PgPoolOptions::new()
    //         .max_connections(5)
    //         .connect(&database_url)
    // })
    // .await?;
    // postgres::migrate(&pool).await?;
//
//     let connection = buckme_messaging::connect(&amqp_url).await?;
//     let events = buckme_messaging::channel(&connection).await?;
//
//     let service = Arc::new(CustomerService::new(
//         PgCustomerRepository::new(pool),
//         AmqpCustomerEvents::new(events),
//     ));
//     let app = interface::http::router(service.clone());
//
//     let listener = tokio::net::TcpListener::bind(http_addr).await?;
//     tracing::info!("customer REST on {http_addr}, gRPC on {grpc_addr}");
//
//     let http = async {
//         axum::serve(listener, app)
//             .with_graceful_shutdown(shutdown_signal())
//             .await
//             .map_err(anyhow::Error::from)
//     };
//     let grpc = async {
//         tonic::transport::Server::builder()
//             .add_service(interface::grpc::server(service))
//             .serve_with_shutdown(grpc_addr, shutdown_signal())
//             .await
//             .map_err(anyhow::Error::from)
//     };
//     tokio::try_join!(http, grpc)?;
    Ok(())
}
