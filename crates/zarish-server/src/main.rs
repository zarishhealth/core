//! Binary entry point for `zarish-server`.

use std::error::Error;

use tokio::net::TcpListener;
use tracing::info;
use zarish_server::{config::Config, routes::app, state::AppState};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let config = Config::from_env()?;
    let listener = TcpListener::bind(config.bind).await?;
    info!(bind = %config.bind, "zarish-server listening");

    axum::serve(listener, app(AppState::new(config)))
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
    info!("shutdown signal received");
}
