use crate::domain::models::AuditEvent;
use crate::domain::ports::AuditRepository;
use sqlx::PgPool;
use async_trait::async_trait;

#[derive(Clone)]
pub struct PostgresRepo {
    pool: PgPool,
}

impl PostgresRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl AuditRepository for PostgresRepo {
    async fn insert(&self, event: &AuditEvent) -> Result<(), anyhow::Error> {
        sqlx::query!(
            r#"
            INSERT INTO audit_events 
            (id, correlation_id, actor_id, actor_type, action, resource_id, resource_type, metadata, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            "#,
            event.id,
            event.correlation_id,
            event.actor.id,
            event.actor.r#type,
            event.action,
            event.resource.id,
            event.resource.r#type,
            event.metadata,
            event.created_at
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
