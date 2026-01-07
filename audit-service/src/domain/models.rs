use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEvent {
    pub id: Uuid,
    pub correlation_id: Option<Uuid>,
    pub actor: Actor,
    pub action: String,
    pub resource: Resource,
    pub metadata: Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Actor {
    pub id: String,
    pub r#type: String, // e.g., "user", "system", "api_key"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resource {
    pub id: String,
    pub r#type: String, // e.g., "order", "settings", "user_profile"
}

impl AuditEvent {
    pub fn new(
        actor: Actor,
        action: String,
        resource: Resource,
        metadata: Value,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            correlation_id: None, // Can be set via builder/chained method
            actor,
            action,
            resource,
            metadata,
            created_at: Utc::now(),
        }
    }
}
