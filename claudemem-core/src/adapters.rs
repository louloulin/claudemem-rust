//! CLI adapters for different input formats
//!
//! Adapters normalize input from various sources (Cursor, Claude Code, raw text)
//! into a common Observation format for consistent processing.

use crate::observation::{Observation, ObservationType};
use chrono::{DateTime, Utc};
use serde_json::Value;
use std::collections::HashMap;
use thiserror::Error;

/// Error type for adapter operations
#[derive(Debug, Error)]
pub enum AdapterError {
    #[error("Failed to parse input: {0}")]
    ParseError(String),

    #[error("Invalid input format: {0}")]
    InvalidFormat(String),

    #[error("Missing required field: {0}")]
    MissingField(String),

    #[error("JSON parsing failed: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("Timestamp parsing failed: {0}")]
    TimestampError(String),
}

/// Result type for adapter operations
pub type AdapterResult<T> = Result<T, AdapterError>;

/// Adapter trait - common interface for all input adapters
pub trait Adapter: Send + Sync {
    /// Parse input and convert to observations
    fn parse(&self, input: &str, session_id: &str) -> AdapterResult<Vec<Observation>>;

    /// Get adapter name
    fn name(&self) -> &str;

    /// Get adapter description
    fn description(&self) -> &str;
}

/// Cursor AI chat adapter
///
/// Parses Cursor AI chat export format which contains user messages and AI responses.
pub struct CursorAdapter;

impl CursorAdapter {
    pub fn new() -> Self {
        Self
    }

    /// Parse a single message from Cursor format
    fn parse_message(msg: &Value, session_id: &str) -> AdapterResult<Observation> {
        let content = msg
            .get("content")
            .and_then(|v| v.as_str())
            .ok_or_else(|| AdapterError::MissingField("content".to_string()))?
            .to_string();

        let role = msg
            .get("role")
            .and_then(|v| v.as_str())
            .unwrap_or("user");

        let observation_type = match role {
            "user" => ObservationType::UserMessage,
            "assistant" | "model" => ObservationType::AssistantMessage,
            _ => ObservationType::SystemEvent,
        };

        let mut observation = Observation::new(
            session_id.to_string(),
            observation_type,
            content,
        )
        .with_metadata("adapter", "cursor")
        .with_metadata("role", role);

        if let Some(model) = msg.get("model").and_then(|v| v.as_str()) {
            observation = observation.with_metadata("model", model);
        }

        if let Some(timestamp_str) = msg.get("timestamp").and_then(|v| v.as_str()) {
            observation = observation.with_metadata("timestamp", timestamp_str);
        }

        Ok(observation)
    }
}

impl Default for CursorAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl Adapter for CursorAdapter {
    fn parse(&self, input: &str, session_id: &str) -> AdapterResult<Vec<Observation>> {
        let json: Value = serde_json::from_str(input)?;

        let messages = json
            .get("messages")
            .and_then(|v| v.as_array())
            .ok_or_else(|| AdapterError::InvalidFormat("Missing messages array".to_string()))?;

        let mut observations = Vec::new();

        for msg in messages {
            match Self::parse_message(msg, session_id) {
                Ok(obs) => {
                    observations.push(obs);
                }
                Err(e) => {
                    tracing::warn!("Failed to parse Cursor message: {}", e);
                    // Continue parsing other messages
                }
            }
        }

        Ok(observations)
    }

    fn name(&self) -> &str {
        "cursor"
    }

    fn description(&self) -> &str {
        "Parses Cursor AI chat export format"
    }
}

/// Claude Code adapter
///
/// Parses Claude Code conversation transcript format (markdown-based).
pub struct ClaudeCodeAdapter;

impl ClaudeCodeAdapter {
    pub fn new() -> Self {
        Self
    }

    /// Parse markdown-based Claude Code transcript
    fn parse_transcript(input: &str) -> AdapterResult<Vec<Observation>> {
        let mut observations = Vec::new();
        let lines: Vec<&str> = input.lines().collect();
        let mut current_content = Vec::new();
        let mut current_role: Option<String> = None;

        for line in lines {
            let trimmed = line.trim();

            // Detect role markers (## or ### followed by space and role name)
            if trimmed.starts_with("## ") || trimmed.starts_with("### ") {
                // Save previous message if exists
                if let Some(role) = &current_role {
                    if !current_content.is_empty() {
                        let content = current_content.join("\n");
                        let observation_type = match role.as_str() {
                            "User" => ObservationType::UserMessage,
                            "Assistant" | "Claude" => ObservationType::AssistantMessage,
                            _ => ObservationType::SystemEvent,
                        };

                        observations.push(
                            Observation::new("".to_string(), observation_type, content)
                                .with_metadata("adapter", "claude-code")
                                .with_metadata("role", role.clone()),
                        );
                    }
                }

                // Start new message - extract role name
                let header = trimmed.trim_start_matches('#').trim();
                current_role = Some(header.to_string());
                current_content.clear();
            } else if current_role.is_some() {
                current_content.push(line);
            }
        }

        // Save last message
        if let Some(role) = &current_role {
            if !current_content.is_empty() {
                let content = current_content.join("\n");
                let observation_type = match role.as_str() {
                    "User" => ObservationType::UserMessage,
                    "Assistant" | "Claude" => ObservationType::AssistantMessage,
                    _ => ObservationType::SystemEvent,
                };

                observations.push(
                    Observation::new("".to_string(), observation_type, content)
                        .with_metadata("adapter", "claude-code")
                        .with_metadata("role", role.clone()),
                );
            }
        }

        Ok(observations)
    }
}

impl Default for ClaudeCodeAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl Adapter for ClaudeCodeAdapter {
    fn parse(&self, input: &str, session_id: &str) -> AdapterResult<Vec<Observation>> {
        let mut observations = Self::parse_transcript(input)?;

        // Set session IDs
        for obs in &mut observations {
            obs.session_id = session_id.to_string();
        }

        Ok(observations)
    }

    fn name(&self) -> &str {
        "claude-code"
    }

    fn description(&self) -> &str {
        "Parses Claude Code transcript format (markdown-based)"
    }
}

/// Raw input adapter
///
/// Treats entire input as a single user message observation.
pub struct RawInputAdapter {
    /// Default observation type for raw input
    default_type: ObservationType,
}

impl RawInputAdapter {
    pub fn new() -> Self {
        Self {
            default_type: ObservationType::UserMessage,
        }
    }

    pub fn with_type(default_type: ObservationType) -> Self {
        Self { default_type }
    }
}

impl Default for RawInputAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl Adapter for RawInputAdapter {
    fn parse(&self, input: &str, session_id: &str) -> AdapterResult<Vec<Observation>> {
        let trimmed = input.trim();

        if trimmed.is_empty() {
            return Ok(Vec::new());
        }

        let observation = Observation::new(
            session_id.to_string(),
            self.default_type.clone(),
            trimmed.to_string(),
        )
        .with_metadata("adapter", "raw");

        Ok(vec![observation])
    }

    fn name(&self) -> &str {
        "raw"
    }

    fn description(&self) -> &str {
        "Treats input as plain text (single observation)"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cursor_adapter_valid_input() {
        let input = r#"
            {
                "messages": [
                    {
                        "role": "user",
                        "content": "Hello, how are you?",
                        "timestamp": "2025-01-01T00:00:00Z"
                    },
                    {
                        "role": "assistant",
                        "content": "I'm doing well, thank you!",
                        "model": "claude-3-5-sonnet"
                    }
                ]
            }
        "#;

        let adapter = CursorAdapter::new();
        let observations = adapter.parse(input, "test-session").unwrap();

        assert_eq!(observations.len(), 2);
        assert_eq!(observations[0].observation_type, ObservationType::UserMessage);
        assert_eq!(
            observations[0].content,
            "Hello, how are you?"
        );
        assert_eq!(
            observations[1].observation_type,
            ObservationType::AssistantMessage
        );
        assert_eq!(
            observations[1].content,
            "I'm doing well, thank you!"
        );
        assert_eq!(
            observations[1].metadata.get("model"),
            Some(&"claude-3-5-sonnet".to_string())
        );
    }

    #[test]
    fn test_cursor_adapter_empty_messages() {
        let input = r#"{"messages": []}"#;

        let adapter = CursorAdapter::new();
        let observations = adapter.parse(input, "test-session").unwrap();

        assert_eq!(observations.len(), 0);
    }

    #[test]
    fn test_cursor_adapter_invalid_json() {
        let input = "not valid json";

        let adapter = CursorAdapter::new();
        let result = adapter.parse(input, "test-session");

        assert!(result.is_err());
    }

    #[test]
    fn test_claude_code_adapter_simple_conversation() {
        let input = r#"
            ## User
            Hello, can you help me?

            ## Assistant
            Of course! What do you need help with?
        "#;

        let adapter = ClaudeCodeAdapter::new();
        let observations = adapter.parse(input, "test-session").unwrap();

        assert_eq!(observations.len(), 2);
        assert_eq!(observations[0].observation_type, ObservationType::UserMessage);
        assert_eq!(observations[0].content.trim(), "Hello, can you help me?");
        assert_eq!(
            observations[1].observation_type,
            ObservationType::AssistantMessage
        );
        assert_eq!(
            observations[1].content.trim(),
            "Of course! What do you need help with?"
        );
    }

    #[test]
    fn test_claude_code_adapter_empty_input() {
        let input = "";

        let adapter = ClaudeCodeAdapter::new();
        let observations = adapter.parse(input, "test-session").unwrap();

        assert_eq!(observations.len(), 0);
    }

    #[test]
    fn test_raw_input_adapter_simple_text() {
        let input = "This is a simple test input";

        let adapter = RawInputAdapter::new();
        let observations = adapter.parse(input, "test-session").unwrap();

        assert_eq!(observations.len(), 1);
        assert_eq!(observations[0].content, "This is a simple test input");
        assert_eq!(
            observations[0].observation_type,
            ObservationType::UserMessage
        );
    }

    #[test]
    fn test_raw_input_adapter_empty_input() {
        let input = "   ";

        let adapter = RawInputAdapter::new();
        let observations = adapter.parse(input, "test-session").unwrap();

        assert_eq!(observations.len(), 0);
    }

    #[test]
    fn test_raw_input_adapter_whitespace_trimmed() {
        let input = "   \n\n  Test content  \n\n   ";

        let adapter = RawInputAdapter::new();
        let observations = adapter.parse(input, "test-session").unwrap();

        assert_eq!(observations.len(), 1);
        assert_eq!(observations[0].content.trim(), "Test content");
    }

    #[test]
    fn test_raw_input_adapter_custom_type() {
        let input = "System notification";

        let adapter = RawInputAdapter::with_type(ObservationType::SystemEvent);
        let observations = adapter.parse(input, "test-session").unwrap();

        assert_eq!(observations.len(), 1);
        assert_eq!(
            observations[0].observation_type,
            ObservationType::SystemEvent
        );
    }

    #[test]
    fn test_adapter_names_and_descriptions() {
        let cursor = CursorAdapter::new();
        let claude = ClaudeCodeAdapter::new();
        let raw = RawInputAdapter::new();

        assert_eq!(cursor.name(), "cursor");
        assert!(cursor.description().contains("Cursor"));

        assert_eq!(claude.name(), "claude-code");
        assert!(claude.description().contains("Claude Code"));

        assert_eq!(raw.name(), "raw");
        assert!(raw.description().contains("plain text"));
    }

    #[test]
    fn test_cursor_adapter_metadata_preservation() {
        let input = r#"
            {
                "messages": [
                    {
                        "role": "user",
                        "content": "Test message",
                        "timestamp": "2025-01-01T12:00:00Z"
                    }
                ]
            }
        "#;

        let adapter = CursorAdapter::new();
        let observations = adapter.parse(input, "test-session").unwrap();

        assert_eq!(observations[0].metadata.get("adapter"), Some(&"cursor".to_string()));
        assert_eq!(observations[0].metadata.get("role"), Some(&"user".to_string()));
    }

    #[test]
    fn test_claude_code_adapter_multiline_content() {
        let input = r#"
            ## User
            This is a
            multiline
            message.

            ## Assistant
            And here is
            a response
            with multiple lines.
        "#;

        let adapter = ClaudeCodeAdapter::new();
        let observations = adapter.parse(input, "test-session").unwrap();

        assert_eq!(observations.len(), 2);
        assert!(observations[0].content.contains("multiline"));
        assert!(observations[1].content.contains("response"));
    }
}
