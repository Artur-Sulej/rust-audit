use crate::domain::models::AuditEvent;
use async_trait::async_trait;

#[async_trait]
pub trait AuditRepository: Send + Sync {
    async fn insert(&self, event: &AuditEvent) -> Result<(), anyhow::Error>;
    // Future: async fn query(&self, filter: &Filter) -> ...
}
