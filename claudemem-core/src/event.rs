//! Event system (inspired by Ralph's EventBus)

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;

/// Error type for event operations
#[derive(Debug, Error)]
pub enum EventError {
    #[error("No handler for event: {0}")]
    NoHandler(String),
    #[error("Event serialization failed: {0}")]
    SerializationError(#[from] serde_json::Error),
}

/// Result type for event operations
pub type Result<T> = std::result::Result<T, EventError>;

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
}

/// Event - the fundamental message unit
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    /// Event topic
    pub topic: Topic,

    /// Event data (JSON)
    pub data: serde_json::Value,

    /// Timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,

    /// Optional correlation ID for event chains
    pub correlation_id: Option<String>,
}

impl Event {
    /// Create a new event
    pub fn new(topic: impl Into<Topic>, data: impl Serialize) -> Result<Self> {
        Ok(Self {
            topic: topic.into(),
            data: serde_json::to_value(data)?,
            timestamp: chrono::Utc::now(),
            correlation_id: None,
        })
    }

    /// Create a new event with correlation ID
    pub fn with_correlation(
        topic: impl Into<Topic>,
        data: impl Serialize,
        correlation_id: String,
    ) -> Result<Self> {
        let mut event = Self::new(topic, data)?;
        event.correlation_id = Some(correlation_id);
        Ok(event)
    }
}

/// Event handler type
pub type EventHandler = Box<dyn Fn(Event) -> Result<Event> + Send + Sync>;

/// EventBus - pub/sub event routing (inspired by Ralph)
#[derive(Default)]
pub struct EventBus {
    handlers: HashMap<String, Vec<EventHandler>>,
}

impl EventBus {
    /// Create a new EventBus
    pub fn new() -> Self {
        Self::default()
    }

    /// Subscribe to a topic pattern
    pub fn subscribe<F>(&mut self, pattern: impl Into<String>, handler: F)
    where
        F: Fn(Event) -> Result<Event> + Send + Sync + 'static,
    {
        let pattern = pattern.into();
        self.handlers
            .entry(pattern)
            .or_default()
            .push(Box::new(handler));
    }

    /// Publish an event to all matching subscribers
    pub fn publish(&self, event: Event) -> Result<Vec<Event>> {
        let mut results = Vec::new();

        for (pattern, handlers) in &self.handlers {
            if event.topic.matches(pattern) {
                for handler in handlers {
                    results.push((handler)(event.clone())?);
                }
            }
        }

        Ok(results)
    }

    /// Publish an event and return the first result
    pub fn publish_first(&self, event: Event) -> Result<Option<Event>> {
        for (pattern, handlers) in &self.handlers {
            if event.topic.matches(pattern) {
                if let Some(handler) = handlers.first() {
                    return Ok(Some((handler)(event.clone())?));
                }
            }
        }
        Ok(None)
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
    fn test_event_creation() {
        let event = Event::new(
            Topic::new("test.event"),
            serde_json::json!({"key": "value"}),
        )
        .unwrap();

        assert_eq!(event.topic.as_str(), "test.event");
        assert_eq!(event.data["key"], "value");
    }

    #[test]
    fn test_event_bus_pub_sub() {
        let mut bus = EventBus::new();

        // Subscribe to events
        bus.subscribe("test.*", |event| {
            Ok(Event::new(Topic::new("test.response"), event.data)?)
        });

        // Publish event
        let event = Event::new(
            Topic::new("test.event"),
            serde_json::json!({"msg": "hello"}),
        )
        .unwrap();
        let results = bus.publish(event).unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].topic.as_str(), "test.response");
    }

    #[test]
    fn test_event_bus_wildcard() {
        let mut bus = EventBus::new();

        bus.subscribe("*", |_event| {
            Ok(Event::new(Topic::new("acked"), serde_json::json!({})).unwrap())
        });

        let event = Event::new(Topic::new("any.event"), serde_json::json!({})).unwrap();
        let result = bus.publish(event);

        assert!(result.is_ok());
    }
}
