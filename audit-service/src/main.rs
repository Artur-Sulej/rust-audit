use std::net::SocketAddr;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;

mod config;
mod domain;
mod adapters;
mod service;

use adapters::repo::PostgresRepo;
use service::AuditService;
use adapters::api::http::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 1. Initialize Telemetry
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "audit_service=debug,tower_http=debug".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting AuditVault Service...");

    // 2. Load Config & DB
    // In a real app, use config crate. For this demo, env vars.
    let db_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    
    tracing::info!("Connecting to Database...");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await
        .expect("Failed to connect to Postgres");

    // 3. DI Container (Wiring)
    let repo = PostgresRepo::new(pool);
    let service = Arc::new(AuditService::new(Arc::new(repo)));
    let state = AppState { service };

    // 4. Build Router
    let app = axum::Router::new()
        .route("/health", axum::routing::get(health_check))
        .route("/events", axum::routing::post(adapters::api::http::create_event))
        .with_state(state);

    // 5. Bind
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    tracing::info!("Listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health_check() -> &'static str {
    "OK"
}
