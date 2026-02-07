//! Observation data structure for capturing tool usage and events

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Unique identifier for an observation
pub type ObservationId = String;

/// Type of observation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ObservationType {
    /// Tool usage (e.g., Read, Edit, Bash)
    ToolUse,
    /// User message
    UserMessage,
    /// Assistant message
    AssistantMessage,
    /// System event
    SystemEvent,
    /// Tool call (function/tool invocation)
    ToolCall,
    /// Tool result (function/tool response)
    ToolResult,
    /// Other type of observation
    Other,
}

impl std::fmt::Display for ObservationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ToolUse => write!(f, "tool_use"),
            Self::UserMessage => write!(f, "user_message"),
            Self::AssistantMessage => write!(f, "assistant_message"),
            Self::SystemEvent => write!(f, "system_event"),
            Self::ToolCall => write!(f, "tool_call"),
            Self::ToolResult => write!(f, "tool_result"),
            Self::Other => write!(f, "other"),
        }
    }
}

/// Observation - a record of an event in the Claude Code session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Observation {
    /// Unique identifier (format: `obs-{uuid}`)
    pub id: ObservationId,

    /// Timestamp when the observation occurred
    pub timestamp: DateTime<Utc>,

    /// Session ID this observation belongs to
    pub session_id: String,

    /// Type of observation
    pub observation_type: ObservationType,

    /// Primary content (e.g., tool output, message content)
    pub content: String,

    /// Metadata (key-value pairs for flexible tagging)
    pub metadata: HashMap<String, String>,

    /// Optional vector embeddings (for semantic search)
    pub embeddings: Option<Vec<f32>>,

    /// Tags for categorization
    pub tags: Vec<String>,
}

impl Observation {
    /// Create a new observation
    pub fn new(session_id: String, observation_type: ObservationType, content: String) -> Self {
        Self {
            id: Self::generate_id(),
            timestamp: Utc::now(),
            session_id,
            observation_type,
            content,
            metadata: HashMap::new(),
            embeddings: None,
            tags: Vec::new(),
        }
    }

    /// Generate a unique observation ID
    ///
    /// Format: `obs-{uuid}`
    pub fn generate_id() -> ObservationId {
        format!("obs-{}", Uuid::new_v4())
    }

    /// Add metadata to the observation
    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }

    /// Add a tag to the observation
    pub fn with_tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }

    /// Set embeddings for the observation
    pub fn with_embeddings(mut self, embeddings: Vec<f32>) -> Self {
        self.embeddings = Some(embeddings);
        self
    }

    /// Returns true if this observation matches the given search query
    pub fn matches_query(&self, query: &str) -> bool {
        let query_lower = query.to_lowercase();
        self.content.to_lowercase().contains(&query_lower)
            || self
                .tags
                .iter()
                .any(|tag| tag.to_lowercase().contains(&query_lower))
            || self
                .metadata
                .values()
                .any(|v| v.to_lowercase().contains(&query_lower))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_observation_creation() {
        let obs = Observation::new(
            "session-123".to_string(),
            ObservationType::ToolUse,
            "Read file content".to_string(),
        );

        assert!(obs.id.starts_with("obs-"));
        assert_eq!(obs.observation_type, ObservationType::ToolUse);
        assert_eq!(obs.content, "Read file content");
    }

    #[test]
    fn test_observation_with_metadata() {
        let obs = Observation::new(
            "session-123".to_string(),
            ObservationType::ToolUse,
            "Read file".to_string(),
        )
        .with_metadata("tool", "Read")
        .with_metadata("file", "test.txt");

        assert_eq!(obs.metadata.len(), 2);
        assert_eq!(obs.metadata.get("tool"), Some(&"Read".to_string()));
    }

    #[test]
    fn test_observation_with_tags() {
        let obs = Observation::new(
            "session-123".to_string(),
            ObservationType::UserMessage,
            "Help me debug".to_string(),
        )
        .with_tag("debugging")
        .with_tag("help");

        assert_eq!(obs.tags.len(), 2);
        assert!(obs.tags.contains(&"debugging".to_string()));
    }

    #[test]
    fn test_observation_matches_query() {
        let obs = Observation::new(
            "session-123".to_string(),
            ObservationType::ToolUse,
            "Read the main.rs file".to_string(),
        )
        .with_tag("rust")
        .with_metadata("file", "main.rs");

        assert!(obs.matches_query("main.rs"));
        assert!(obs.matches_query("rust"));
        assert!(obs.matches_query("MAIN.RS")); // case-insensitive
        assert!(!obs.matches_query("python"));
    }
}
