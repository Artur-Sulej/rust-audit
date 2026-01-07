use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use crate::domain::models::AuditEvent;
use crate::service::AuditService;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub service: Arc<AuditService>,
}

pub async fn create_event(
    State(state): State<AppState>,
    Json(event): Json<AuditEvent>,
) -> impl IntoResponse {
    match state.service.ingest_event(event).await {
        Ok(_) => StatusCode::CREATED,
        Err(e) => {
            tracing::error!("Failed to ingest event: {:?}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}
