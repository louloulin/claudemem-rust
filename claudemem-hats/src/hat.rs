//! Hat trait and core hat implementations

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::fmt::Debug;
use uuid::Uuid;

/// Unique hat identifier
pub type HatId = String;

/// Hat trait for role-based orchestration
#[async_trait]
pub trait Hat: Send + Sync + Debug {
    /// Hat ID
    fn id(&self) -> &HatId;

    /// Hat name
    fn name(&self) -> &str;

    /// Hat description
    fn description(&self) -> &str;

    /// Topics this hat subscribes to
    fn subscriptions(&self) -> &[Topic];

    /// Topics this hat publishes to
    fn publishes(&self) -> &[Topic];

    /// Hat instructions (for AI agent context)
    fn instructions(&self) -> &str;

    /// Execute the hat's task
    async fn execute(&self, input: HatInput) -> anyhow::Result<HatOutput>;

    /// Check if this hat can handle the given event
    fn can_handle(&self, event: &str) -> bool {
        self.subscriptions()
            .iter()
            .any(|sub| sub.matches_event(event))
    }

    /// Convert to Arc for registry storage
    fn into_arc(self) -> std::sync::Arc<dyn Hat>
    where
        Self: Sized + 'static,
    {
        std::sync::Arc::new(self)
    }
}

/// Topic for event routing (supports wildcards)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Topic(String);

impl Topic {
    /// Create a new topic
    pub fn new(topic: impl Into<String>) -> Self {
        Self(topic.into())
    }

    /// Get the topic string
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Check if this topic matches a pattern (supports wildcard *)
    pub fn matches(&self, pattern: &str) -> bool {
        let topic = self.as_str();

        // Exact match
        if topic == pattern {
            return true;
        }

        // Wildcard match (e.g., "observation.*" matches "observation.captured")
        if let Some(prefix) = pattern.strip_suffix(".*") {
            return topic.starts_with(prefix) && topic.len() > prefix.len();
        }

        // Global wildcard
        if pattern == "*" {
            return true;
        }

        false
    }

    /// Check if this pattern matches an event topic (reverse of matches)
    ///
    /// This is used when self is a pattern (e.g., "observation.*")
    /// and we want to check if it matches a specific event (e.g., "observation.captured")
    pub fn matches_event(&self, event: &str) -> bool {
        let pattern = self.as_str();

        // Exact match
        if pattern == event {
            return true;
        }

        // Wildcard match (e.g., "observation.*" matches "observation.captured")
        if let Some(prefix) = pattern.strip_suffix(".*") {
            return event.starts_with(prefix) && event.len() > prefix.len();
        }

        // Global wildcard
        if pattern == "*" {
            return true;
        }

        false
    }
}

impl<S> From<S> for Topic
where
    S: Into<String>,
{
    fn from(s: S) -> Self {
        Self::new(s)
    }
}

/// Input to a hat
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HatInput {
    /// Event type
    pub event: String,
    /// Input data
    pub data: serde_json::Value,
    /// Correlation ID for event chains
    pub correlation_id: Option<String>,
}

/// Output from a hat
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HatOutput {
    /// Success flag
    pub success: bool,
    /// Output data
    pub data: serde_json::Value,
    /// Events to publish
    pub events: Vec<String>,
}

/// Enhanced hat implementation with subscriptions/publishes
#[derive(Debug, Clone)]
pub struct EnhancedHat {
    id: HatId,
    name: String,
    description: String,
    subscriptions: Vec<Topic>,
    publishes: Vec<Topic>,
    instructions: String,
    handler: Option<HandlerFn>,
}

type HandlerFn = fn(HatInput) -> anyhow::Result<HatOutput>;

impl EnhancedHat {
    /// Create a new enhanced hat
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        subscriptions: Vec<Topic>,
        publishes: Vec<Topic>,
        instructions: impl Into<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.into(),
            description: description.into(),
            subscriptions,
            publishes,
            instructions: instructions.into(),
            handler: None,
        }
    }

    /// Set the handler function
    pub fn with_handler(mut self, handler: HandlerFn) -> Self {
        self.handler = Some(handler);
        self
    }

    /// Create a hat with a handler
    pub fn with_handler_fn(
        name: impl Into<String>,
        description: impl Into<String>,
        subscriptions: Vec<Topic>,
        publishes: Vec<Topic>,
        instructions: impl Into<String>,
        handler: HandlerFn,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.into(),
            description: description.into(),
            subscriptions,
            publishes,
            instructions: instructions.into(),
            handler: Some(handler),
        }
    }
}

#[async_trait]
impl Hat for EnhancedHat {
    fn id(&self) -> &HatId {
        &self.id
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> &str {
        &self.description
    }

    fn subscriptions(&self) -> &[Topic] {
        &self.subscriptions
    }

    fn publishes(&self) -> &[Topic] {
        &self.publishes
    }

    fn instructions(&self) -> &str {
        &self.instructions
    }

    async fn execute(&self, input: HatInput) -> anyhow::Result<HatOutput> {
        if let Some(handler) = self.handler {
            (handler)(input)
        } else {
            tracing::info!("Hat '{}' executing event '{}'", self.name, input.event);
            Ok(HatOutput {
                success: true,
                data: serde_json::json!({"hat": self.name}),
                events: vec![],
            })
        }
    }
}

/// Basic hat implementation (backward compatible)
#[derive(Debug)]
pub struct BasicHat {
    name: String,
    description: String,
    handles: Vec<String>,
}

impl BasicHat {
    /// Create a new basic hat
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        handles: Vec<String>,
    ) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            handles,
        }
    }
}

#[async_trait]
impl Hat for BasicHat {
    fn id(&self) -> &HatId {
        static ID: HatId = String::new();
        &ID
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> &str {
        &self.description
    }

    fn subscriptions(&self) -> &[Topic] {
        // Convert handles to Topics
        // Note: This is a temporary workaround for backward compatibility
        &[]
    }

    fn publishes(&self) -> &[Topic] {
        &[]
    }

    fn instructions(&self) -> &str {
        ""
    }

    async fn execute(&self, input: HatInput) -> anyhow::Result<HatOutput> {
        tracing::info!("Hat '{}' executing event '{}'", self.name, input.event);
        Ok(HatOutput {
            success: true,
            data: serde_json::json!({"hat": self.name}),
            events: vec![],
        })
    }

    fn can_handle(&self, event: &str) -> bool {
        self.handles.contains(&event.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_topic_matching() {
        let topic = Topic::new("observation.captured");

        assert!(topic.matches("observation.captured")); // exact
        assert!(topic.matches("observation.*")); // wildcard
        assert!(topic.matches("*")); // global
        assert!(!topic.matches("summary.*")); // different
    }

    #[test]
    fn test_enhanced_hat() {
        let hat = EnhancedHat::new(
            "test",
            "Test hat",
            vec![Topic::new("test.event")],
            vec![Topic::new("test.response")],
            "Test instructions",
        );

        assert_eq!(hat.name(), "test");
        assert!(hat.can_handle("test.event"));
        assert!(!hat.can_handle("other.event"));
    }

    #[test]
    fn test_basic_hat() {
        let hat = BasicHat::new("test", "Test hat", vec!["test.event".to_string()]);
        assert_eq!(hat.name(), "test");
        assert!(hat.can_handle("test.event"));
        assert!(!hat.can_handle("other.event"));
    }
}
