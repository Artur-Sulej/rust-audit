use crate::domain::models::AuditEvent;
use crate::domain::ports::AuditRepository;
use std::sync::Arc;

pub struct AuditService {
    repo: Arc<dyn AuditRepository>,
}

impl AuditService {
    pub fn new(repo: Arc<dyn AuditRepository>) -> Self {
        Self { repo }
    }

    pub async fn ingest_event(&self, event: AuditEvent) -> Result<(), anyhow::Error> {
        // Business Logic: specialized validation could go here
        // e.g. "Ensure actor_id is not empty"
        if event.actor.id.is_empty() {
            return Err(anyhow::anyhow!("Actor ID cannot be empty"));
        }

        self.repo.insert(&event).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::models::{Actor, Resource};
    use serde_json::json;
    use tokio::sync::Mutex;

    // Manual Mock for Unit Testing
    struct MockRepo {
        events: Mutex<Vec<AuditEvent>>,
    }

    #[async_trait]
    impl AuditRepository for MockRepo {
        async fn insert(&self, event: &AuditEvent) -> Result<(), anyhow::Error> {
            self.events.lock().await.push(event.clone());
            Ok(())
        }
    }

    #[tokio::test]
    async fn test_ingest_event_success() {
        let mock_repo = Arc::new(MockRepo {
            events: Mutex::new(Vec::new()),
        });
        let service = AuditService::new(mock_repo.clone());

        let event = AuditEvent::new(
            Actor { id: "user_1".into(), r#type: "user".into() },
            "LOGIN".into(),
            Resource { id: "sys".into(), r#type: "system".into() },
            json!({})
        );

        let result = service.ingest_event(event).await;
        assert!(result.is_ok());

        let events = mock_repo.events.lock().await;
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].action, "LOGIN");
    }
}
