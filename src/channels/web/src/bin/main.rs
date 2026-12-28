use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Result, anyhow};
use clap::Parser;

use buckme_common::{init_tracing, shutdown_signal};
use web_channel::domain::{repository::Repository, service::Service};

#[derive(Debug, Parser)]
#[command(version, about)]
struct Config {
    #[arg(long, env = "HTTP_ADDR")]
    http_addr: SocketAddr,
    #[arg(long, env = "DATABASE_PATH")]
    database_path: PathBuf,
}

#[tokio::main]
async fn main() -> Result<()> {
    let _tracing = init_tracing("web-channel");
    let config = Config::parse();

    let repo = Repository::new(&config.database_path)
        .await
        .map_err(|err| anyhow!(err))?;
    let service = Arc::new(Service::new(repo).map_err(|err| anyhow!(err))?);
    let app = web_channel::router(service);

    let listener = tokio::net::TcpListener::bind(config.http_addr).await?;
    tracing::info!(http_addr = %listener.local_addr()?, database_path = %config.database_path.display(), "Web channel is listening");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}
