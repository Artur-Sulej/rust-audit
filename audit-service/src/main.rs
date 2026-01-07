use std::net::SocketAddr;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod config;
mod domain;
mod adapters;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 1. Load Config
    // let settings = config::Settings::new()?; // TODO: Use settings

    // 2. Initialize Telemetry
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "audit_service=debug,tower_http=debug".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting AuditVault Service...");

    // 3. Build our Application Router
    let app = axum::Router::new()
        .route("/health", axum::routing::get(health_check));

    // 4. Bind to address
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    tracing::info!("Listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health_check() -> &'static str {
    "OK"
}
