//! Hat registry for managing available hats

use super::hat::Hat;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use tokio::sync::RwLock;

/// Registry of available hats with prefix index for O(1) lookups
pub struct HatRegistry {
    hats: RwLock<HashMap<String, Arc<dyn Hat>>>,
    /// Prefix index: maps topic prefix to set of hat names
    /// e.g., "observation" -> {"observation_capture", "storage"}
    prefix_index: RwLock<HashMap<String, HashSet<String>>>,
}

impl HatRegistry {
    /// Create a new hat registry
    pub fn new() -> Self {
        Self {
            hats: RwLock::new(HashMap::new()),
            prefix_index: RwLock::new(HashMap::new()),
        }
    }

    /// Register a hat
    pub async fn register(&self, hat: Arc<dyn Hat>) {
        let name = hat.name().to_string();
        let subscriptions: Vec<String> = hat
            .subscriptions()
            .iter()
            .map(|t| t.as_str().to_string())
            .collect();

        // Add to hats map
        self.hats.write().await.insert(name.clone(), hat);

        // Update prefix index
        let mut index = self.prefix_index.write().await;
        for sub in subscriptions {
            let prefix = extract_prefix(&sub);
            index
                .entry(prefix)
                .or_insert_with(HashSet::new)
                .insert(name.clone());
        }

        tracing::info!("Hat '{}' registered", name);
    }

    /// Get a hat by name
    pub async fn get(&self, name: &str) -> Option<Arc<dyn Hat>> {
        self.hats.read().await.get(name).cloned()
    }

    /// List all registered hats
    pub async fn list(&self) -> Vec<String> {
        self.hats.read().await.keys().cloned().collect()
    }

    /// Find hats that can handle an event
    pub async fn find_handlers(&self, event: &str) -> Vec<Arc<dyn Hat>> {
        let hats = self.hats.read().await;

        // First, try prefix lookup for O(1) performance
        let event_prefix = extract_prefix(event);
        let index = self.prefix_index.read().await;

        if let Some(candidate_names) = index.get(&event_prefix) {
            let candidates: Vec<Arc<dyn Hat>> = candidate_names
                .iter()
                .filter_map(|name| hats.get(name).cloned())
                .collect();

            // Filter candidates by exact subscription matching
            let matching: Vec<Arc<dyn Hat>> = candidates
                .into_iter()
                .filter(|hat| hat.can_handle(event))
                .collect();

            if !matching.is_empty() {
                return matching;
            }
        }

        // Fallback: check all hats (for wildcard subscriptions)
        hats.values()
            .filter(|hat| hat.can_handle(event))
            .cloned()
            .collect()
    }

    /// Get hat information
    pub async fn hat_info(&self, name: &str) -> Option<HatInfo> {
        let hat = self.get(name).await?;
        Some(HatInfo {
            id: hat.id().clone(),
            name: hat.name().to_string(),
            description: hat.description().to_string(),
            subscriptions: hat
                .subscriptions()
                .iter()
                .map(|t| t.as_str().to_string())
                .collect(),
            publishes: hat
                .publishes()
                .iter()
                .map(|t| t.as_str().to_string())
                .collect(),
            instructions: hat.instructions().to_string(),
        })
    }

    /// Unregister a hat
    pub async fn unregister(&self, name: &str) -> bool {
        let hat = self.hats.write().await.remove(name);

        if hat.is_some() {
            // Remove from prefix index
            let mut index = self.prefix_index.write().await;
            for (_, hat_names) in index.iter_mut() {
                hat_names.remove(name);
            }
            tracing::info!("Hat '{}' unregistered", name);
            true
        } else {
            false
        }
    }
}

impl Default for HatRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Extract prefix from a topic (first segment before '.')
fn extract_prefix(topic: &str) -> String {
    topic.split('.').next().unwrap_or("*").to_string()
}

/// Hat information
#[derive(Debug, Clone, serde::Serialize)]
pub struct HatInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub subscriptions: Vec<String>,
    pub publishes: Vec<String>,
    pub instructions: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hat::{EnhancedHat, Topic};

    #[tokio::test]
    async fn test_registry() {
        let registry = HatRegistry::new();
        let hat: Arc<dyn Hat> = Arc::new(EnhancedHat::new(
            "test",
            "Test hat",
            vec![Topic::new("test.event")],
            vec![Topic::new("test.response")],
            "Test instructions",
        ));

        registry.register(hat).await;
        assert!(registry.get("test").await.is_some());

        let handlers = registry.find_handlers("test.event").await;
        assert_eq!(handlers.len(), 1);
    }

    #[tokio::test]
    async fn test_prefix_index() {
        let registry = HatRegistry::new();

        // Register multiple hats with same prefix
        let hat1: Arc<dyn Hat> = Arc::new(EnhancedHat::new(
            "observation_capture",
            "Capture hat",
            vec![Topic::new("observation.captured")],
            vec![],
            "Instructions",
        ));

        let hat2: Arc<dyn Hat> = Arc::new(EnhancedHat::new(
            "observation_storage",
            "Storage hat",
            vec![Topic::new("observation.stored")],
            vec![],
            "Instructions",
        ));

        registry.register(hat1).await;
        registry.register(hat2).await;

        // Find handlers using prefix lookup
        let handlers = registry.find_handlers("observation.captured").await;
        assert_eq!(handlers.len(), 1);
        assert_eq!(handlers[0].name(), "observation_capture");
    }

    #[tokio::test]
    async fn test_wildcard_subscriptions() {
        let registry = HatRegistry::new();
        let hat: Arc<dyn Hat> = Arc::new(EnhancedHat::new(
            "wildcard",
            "Wildcard hat",
            vec![Topic::new("observation.*")],
            vec![],
            "Instructions",
        ));

        registry.register(hat).await;

        // Should match all observation.* events
        assert_eq!(
            registry.find_handlers("observation.captured").await.len(),
            1
        );
        assert_eq!(registry.find_handlers("observation.stored").await.len(), 1);
        assert_eq!(
            registry.find_handlers("observation.compressed").await.len(),
            1
        );
        assert_eq!(registry.find_handlers("search.request").await.len(), 0);
    }

    #[tokio::test]
    async fn test_hat_info() {
        let registry = HatRegistry::new();
        let hat: Arc<dyn Hat> = Arc::new(EnhancedHat::new(
            "test",
            "Test hat",
            vec![Topic::new("test.event")],
            vec![Topic::new("test.response")],
            "Test instructions",
        ));

        registry.register(hat).await;

        let info = registry.hat_info("test").await.unwrap();
        assert_eq!(info.name, "test");
        assert_eq!(info.description, "Test hat");
        assert_eq!(info.subscriptions, vec!["test.event"]);
        assert_eq!(info.publishes, vec!["test.response"]);
    }
}
