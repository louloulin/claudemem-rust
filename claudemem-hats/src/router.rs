//! Hat router for event dispatch

use super::HatRegistry;
use crate::hat::{HatInput, HatOutput};
use std::sync::Arc;

/// Router for dispatching events to hats
pub struct HatRouter {
    registry: Arc<HatRegistry>,
}

impl HatRouter {
    /// Create a new hat router
    pub fn new(registry: Arc<HatRegistry>) -> Self {
        Self { registry }
    }

    /// Route an event to the appropriate hat
    pub async fn route(&self, event: &str, data: serde_json::Value) -> anyhow::Result<HatOutput> {
        let handlers = self.registry.find_handlers(event).await;

        if handlers.is_empty() {
            anyhow::bail!("No handler found for event: {}", event);
        }

        if handlers.len() > 1 {
            tracing::warn!("Multiple handlers found for event '{}', using first", event);
        }

        let hat = &handlers[0];
        let input = HatInput {
            event: event.to_string(),
            data,
            correlation_id: None,
        };

        hat.execute(input).await
    }

    /// Route to a specific hat by name
    pub async fn route_to(
        &self,
        hat_name: &str,
        event: &str,
        data: serde_json::Value,
    ) -> anyhow::Result<HatOutput> {
        let hat = self
            .registry
            .get(hat_name)
            .await
            .ok_or_else(|| anyhow::anyhow!("Hat not found: {}", hat_name))?;

        let input = HatInput {
            event: event.to_string(),
            data,
            correlation_id: None,
        };

        hat.execute(input).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hat::BasicHat;

    #[tokio::test]
    async fn test_router() {
        let registry = Arc::new(HatRegistry::new());
        let hat = Arc::new(BasicHat::new(
            "test",
            "Test hat",
            vec!["test.event".to_string()],
        ));
        registry.register(hat).await;

        let router = HatRouter::new(registry);
        let result = router.route("test.event", serde_json::json!({})).await;
        assert!(result.is_ok());
        assert!(result.unwrap().success);
    }
}
