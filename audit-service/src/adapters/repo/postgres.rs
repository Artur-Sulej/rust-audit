use crate::domain::models::AuditEvent;
use sqlx::PgPool;
use std::sync::Arc;

#[derive(Clone)]
pub struct PostgresRepo {
    pool: PgPool,
}

impl PostgresRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn insert(&self, event: &AuditEvent) -> Result<(), sqlx::Error> {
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
