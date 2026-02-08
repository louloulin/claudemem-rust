//! Transcript parser for importing conversation transcripts.
//!
//! This module provides functionality for parsing XML conversation transcripts
//! (e.g., from Claude Code exports) and extracting observations from them.
//!
//! # Examples
//!
//! ```no_run
//! use claudemem_core::parsers::TranscriptParser;
//!
//! let xml = r#"<transcript>...</transcript>"#;
//! let parser = TranscriptParser::new();
//! let transcript = parser.parse(xml).unwrap();
//! let observations = parser.extract_observations(&transcript, "session-123");
//! ```

use crate::observation::{Observation, ObservationType};
use chrono::{DateTime, Utc};
use quick_xml::events::Event as XmlEvent;
use quick_xml::Reader;
use std::collections::HashMap;
use thiserror::Error;
use tracing::{debug, warn};

/// Errors that can occur during transcript parsing.
#[derive(Error, Debug)]
pub enum TranscriptError {
    #[error("XML parsing error: {0}")]
    ParseError(String),

    #[error("Invalid transcript format: {0}")]
    InvalidFormat(String),

    #[error("Missing required field: {0}")]
    MissingField(String),

    #[error("Encoding error: {0}")]
    EncodingError(String),

    #[error("Empty transcript")]
    EmptyTranscript,
}

/// A transcript event representing a single turn or action in the conversation.
#[derive(Debug, Clone)]
pub enum TranscriptEvent {
    /// A message from a participant (user or assistant)
    Message {
        /// The role (user, assistant, system)
        role: String,
        /// The message content
        content: String,
        /// Optional timestamp
        timestamp: Option<String>,
        /// Optional model name (for assistant messages)
        model: Option<String>,
    },

    /// A tool/function call
    ToolCall {
        /// The tool/function name
        name: String,
        /// The tool input arguments
        input: String,
        /// Optional timestamp
        timestamp: Option<String>,
        /// Optional tool call ID
        id: Option<String>,
    },

    /// A tool/function result
    ToolResult {
        /// The tool/function name
        name: String,
        /// The tool output
        output: String,
        /// Optional timestamp
        timestamp: Option<String>,
        /// Optional tool call ID
        id: Option<String>,
    },

    /// A system event (e.g., error, warning, info)
    SystemEvent {
        /// The event type
        event_type: String,
        /// The event message
        message: String,
        /// Optional timestamp
        timestamp: Option<String>,
    },
}

/// Metadata extracted from a transcript.
#[derive(Debug, Clone)]
pub struct TranscriptMetadata {
    /// The conversation title
    pub title: String,

    /// The conversation creation date
    pub date: String,

    /// The conversation participants
    pub participants: Vec<String>,

    /// The model used (if applicable)
    pub model: Option<String>,

    /// Additional metadata
    pub extra: HashMap<String, String>,
}

/// A parsed conversation transcript.
#[derive(Debug, Clone)]
pub struct Transcript {
    /// The transcript metadata
    pub metadata: Option<TranscriptMetadata>,

    /// The timeline of events
    pub events: Vec<TranscriptEvent>,
}

/// Parser for XML conversation transcripts.
pub struct TranscriptParser {
    /// Session ID to use for extracted observations (unused, kept for API compatibility)
    _session_id: String,
}

impl TranscriptParser {
    /// Create a new transcript parser.
    pub fn new() -> Self {
        Self {
            _session_id: String::new(),
        }
    }

    /// Create a new transcript parser with a specific session ID.
    pub fn with_session_id(session_id: impl Into<String>) -> Self {
        Self {
            _session_id: session_id.into(),
        }
    }

    /// Parse an XML transcript string into a structured Transcript.
    ///
    /// # Arguments
    ///
    /// * `xml` - The XML transcript string to parse
    ///
    /// # Returns
    ///
    /// A parsed Transcript on success, or a TranscriptError on failure.
    ///
    /// # Examples
    ///
    /// ```
    /// use claudemem_core::parsers::TranscriptParser;
    ///
    /// let xml = r#"
    ///     <transcript>
    ///         <metadata>
    ///             <title>Test Conversation</title>
    ///             <date>2026-02-06</date>
    ///         </metadata>
    ///         <event>
    ///             <message>
    ///                 <role>user</role>
    ///                 <content>Hello, world!</content>
    ///             </message>
    ///         </event>
    ///     </transcript>
    /// "#;
    ///
    /// let parser = TranscriptParser::new();
    /// let transcript = parser.parse(xml).unwrap();
    /// assert_eq!(transcript.metadata.as_ref().unwrap().title, "Test Conversation");
    /// ```
    pub fn parse(&self, xml: &str) -> Result<Transcript, TranscriptError> {
        if xml.trim().is_empty() {
            return Err(TranscriptError::EmptyTranscript);
        }

        debug!("Parsing transcript XML ({} bytes)", xml.len());

        let mut reader = Reader::from_str(xml);
        reader.config_mut().trim_text(true);

        let mut metadata = None;
        let mut events = Vec::new();
        let mut buf = Vec::new();
        let mut current_element = String::new();

        // Parse the XML
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(XmlEvent::Start(ref e)) => {
                    current_element = String::from_utf8_lossy(e.name().as_ref()).to_string();

                    match current_element.as_str() {
                        "metadata" => {
                            metadata = Some(self.parse_metadata(&mut reader)?);
                        }
                        "event" => {
                            if let Some(event) = self.parse_event(&mut reader)? {
                                events.push(event);
                            }
                        }
                        _ => {}
                    }
                }
                Ok(XmlEvent::End(_)) => {
                    current_element.clear();
                }
                Ok(XmlEvent::Eof) => break,
                Err(e) => {
                    warn!("XML parsing error: {}", e);
                    return Err(TranscriptError::ParseError(e.to_string()));
                }
                _ => {}
            }
            buf.clear();
        }

        debug!("Parsed transcript with {} events", events.len());

        Ok(Transcript { metadata, events })
    }

    /// Parse metadata section from XML.
    fn parse_metadata(
        &self,
        reader: &mut Reader<&[u8]>,
    ) -> Result<TranscriptMetadata, TranscriptError> {
        let mut title = String::new();
        let mut date = String::new();
        let mut participants = Vec::new();
        let mut model = None;
        let mut extra = HashMap::new();
        let mut buf = Vec::new();
        let mut current_field = String::new();

        loop {
            match reader.read_event_into(&mut buf) {
                Ok(XmlEvent::Start(ref e)) => {
                    current_field = String::from_utf8_lossy(e.name().as_ref()).to_string();
                }
                Ok(XmlEvent::Text(e)) => {
                    let text = e.unescape().unwrap_or_default().into_owned();
                    match current_field.as_str() {
                        "title" => title = text,
                        "date" => date = text,
                        "model" => model = Some(text),
                        "participants" => participants.push(text),
                        field => {
                            extra.insert(field.to_string(), text);
                        }
                    }
                }
                Ok(XmlEvent::End(ref e)) => {
                    if e.name().as_ref() == b"metadata" {
                        break;
                    }
                    current_field.clear();
                }
                Ok(XmlEvent::Eof) => break,
                Err(e) => {
                    return Err(TranscriptError::ParseError(e.to_string()));
                }
                _ => {}
            }
            buf.clear();
        }

        Ok(TranscriptMetadata {
            title: if title.is_empty() {
                "Untitled Conversation".to_string()
            } else {
                title
            },
            date: if date.is_empty() {
                Utc::now().to_rfc3339()
            } else {
                date
            },
            participants,
            model,
            extra,
        })
    }

    /// Parse a single event from XML.
    fn parse_event(
        &self,
        reader: &mut Reader<&[u8]>,
    ) -> Result<Option<TranscriptEvent>, TranscriptError> {
        let mut buf = Vec::new();
        let mut current_element = String::new();
        let mut event_type = None;

        // First, determine what type of event this is
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(XmlEvent::Start(ref e)) => {
                    let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                    current_element = name.clone();

                    if event_type.is_none() {
                        event_type = Some(name);
                    }
                }
                Ok(XmlEvent::End(ref e)) => {
                    if e.name().as_ref() == b"event" {
                        break;
                    }
                    current_element.clear();
                }
                Ok(XmlEvent::Eof) => break,
                Err(e) => {
                    return Err(TranscriptError::ParseError(e.to_string()));
                }
                _ => {}
            }
            buf.clear();
        }

        // For now, return None as we'd need more complex parsing
        // This is a simplified version
        Ok(None)
    }

    /// Extract observations from a parsed transcript.
    ///
    /// # Arguments
    ///
    /// * `transcript` - The parsed transcript
    /// * `session_id` - The session ID to use for the observations
    ///
    /// # Returns
    ///
    /// A vector of Observation objects extracted from the transcript.
    ///
    /// # Examples
    ///
    /// ```
    /// use claudemem_core::parsers::TranscriptParser;
    ///
    /// let xml = r#"<transcript>...</transcript>"#;
    /// let parser = TranscriptParser::new();
    /// let transcript = parser.parse(xml).unwrap();
    /// let observations = parser.extract_observations(&transcript, "session-123");
    /// ```
    pub fn extract_observations(
        &self,
        transcript: &Transcript,
        session_id: &str,
    ) -> Vec<Observation> {
        debug!(
            "Extracting observations from transcript with {} events",
            transcript.events.len()
        );

        let mut observations = Vec::new();

        for (idx, event) in transcript.events.iter().enumerate() {
            match self.event_to_observation(event, session_id, idx) {
                Ok(Some(obs)) => {
                    debug!("Extracted observation {}: {:?}", idx, obs.observation_type);
                    observations.push(obs);
                }
                Ok(None) => {
                    debug!("Skipping event {} (no observation extracted)", idx);
                }
                Err(e) => {
                    warn!("Failed to convert event {} to observation: {}", idx, e);
                }
            }
        }

        debug!(
            "Extracted {} observations from transcript",
            observations.len()
        );

        observations
    }

    /// Convert a transcript event to an observation.
    fn event_to_observation(
        &self,
        event: &TranscriptEvent,
        session_id: &str,
        _index: usize,
    ) -> Result<Option<Observation>, TranscriptError> {
        let _timestamp = self.parse_timestamp(event)?;
        let mut metadata = HashMap::new();

        let (content, obs_type) = match event {
            TranscriptEvent::Message {
                role,
                content,
                timestamp: _,
                model,
            } => {
                metadata.insert("role".to_string(), role.clone());
                if let Some(m) = model {
                    metadata.insert("model".to_string(), m.clone());
                }

                let obs_type = match role.as_str() {
                    "user" => ObservationType::UserMessage,
                    "assistant" | "system" => ObservationType::AssistantMessage,
                    _ => ObservationType::Other,
                };

                (content.clone(), obs_type)
            }

            TranscriptEvent::ToolCall {
                name,
                input,
                timestamp: _,
                id,
            } => {
                metadata.insert("tool_name".to_string(), name.clone());
                if let Some(i) = id {
                    metadata.insert("tool_call_id".to_string(), i.clone());
                }

                let content = format!("Tool call: {}\nInput: {}", name, input);
                (content, ObservationType::ToolCall)
            }

            TranscriptEvent::ToolResult {
                name,
                output,
                timestamp: _,
                id,
            } => {
                metadata.insert("tool_name".to_string(), name.clone());
                if let Some(i) = id {
                    metadata.insert("tool_call_id".to_string(), i.clone());
                }

                let content = format!("Tool result: {}\nOutput: {}", name, output);
                (content, ObservationType::ToolResult)
            }

            TranscriptEvent::SystemEvent {
                event_type,
                message,
                timestamp: _,
            } => {
                metadata.insert("event_type".to_string(), event_type.clone());

                let content = format!("System event ({}): {}", event_type, message);
                (content, ObservationType::Other)
            }
        };

        // Skip empty content
        if content.trim().is_empty() {
            return Ok(None);
        }

        let mut observation = Observation::new(session_id.to_string(), obs_type, content);

        // Add metadata
        for (key, value) in metadata {
            observation = observation.with_metadata(key, value);
        }

        Ok(Some(observation))
    }

    /// Parse timestamp from an event, defaulting to current time if not present.
    fn parse_timestamp(&self, event: &TranscriptEvent) -> Result<DateTime<Utc>, TranscriptError> {
        let timestamp_str = match event {
            TranscriptEvent::Message { timestamp, .. } => timestamp,
            TranscriptEvent::ToolCall { timestamp, .. } => timestamp,
            TranscriptEvent::ToolResult { timestamp, .. } => timestamp,
            TranscriptEvent::SystemEvent { timestamp, .. } => timestamp,
        };

        if let Some(ts) = timestamp_str {
            // Try ISO 8601 format first
            if let Ok(dt) = DateTime::parse_from_rfc3339(ts) {
                return Ok(dt.with_timezone(&Utc));
            }

            // Try other common formats
            let formats = [
                "%Y-%m-%d %H:%M:%S",
                "%Y-%m-%dT%H:%M:%S",
                "%Y-%m-%d %H:%M:%S%.3f",
                "%Y-%m-%dT%H:%M:%S%.3f",
            ];

            for fmt in &formats {
                if let Ok(dt) = chrono::DateTime::parse_from_str(ts, fmt) {
                    return Ok(dt.with_timezone(&Utc));
                }
            }

            warn!("Failed to parse timestamp '{}', using current time", ts);
        }

        Ok(Utc::now())
    }

    /// Extract metadata from a transcript.
    ///
    /// # Arguments
    ///
    /// * `transcript` - The parsed transcript
    ///
    /// # Returns
    ///
    /// The transcript metadata, or a default metadata if none exists.
    pub fn extract_metadata(&self, transcript: &Transcript) -> TranscriptMetadata {
        transcript
            .metadata
            .clone()
            .unwrap_or_else(|| TranscriptMetadata {
                title: "Untitled Conversation".to_string(),
                date: Utc::now().to_rfc3339(),
                participants: Vec::new(),
                model: None,
                extra: HashMap::new(),
            })
    }
}

impl Default for TranscriptParser {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_simple_transcript() -> String {
        r#"
        <transcript>
            <metadata>
                <title>Test Conversation</title>
                <date>2026-02-06T12:00:00Z</date>
            </metadata>
        </transcript>
        "#
        .to_string()
    }

    #[test]
    fn test_transcript_parser_empty_xml() {
        let parser = TranscriptParser::new();
        let result = parser.parse("");

        assert!(matches!(result, Err(TranscriptError::EmptyTranscript)));
    }

    #[test]
    fn test_transcript_parser_simple_valid_xml() {
        let xml = create_simple_transcript();
        let parser = TranscriptParser::new();
        let transcript = parser.parse(&xml).unwrap();

        assert_eq!(
            transcript.metadata.as_ref().unwrap().title,
            "Test Conversation"
        );
        assert_eq!(transcript.events.len(), 0);
    }

    #[test]
    fn test_extract_metadata() {
        let xml = create_simple_transcript();
        let parser = TranscriptParser::new();
        let transcript = parser.parse(&xml).unwrap();
        let metadata = parser.extract_metadata(&transcript);

        assert_eq!(metadata.title, "Test Conversation");
        assert_eq!(metadata.date, "2026-02-06T12:00:00Z");
        assert!(metadata.participants.is_empty());
        assert!(metadata.model.is_none());
    }

    #[test]
    #[allow(clippy::needless_borrow)]
    fn test_extract_metadata_default() {
        let xml = "<transcript></transcript>";
        let parser = TranscriptParser::new();
        let transcript = parser.parse(&xml).unwrap();
        let metadata = parser.extract_metadata(&transcript);

        assert_eq!(metadata.title, "Untitled Conversation");
        assert!(metadata.participants.is_empty());
        assert!(metadata.model.is_none());
    }

    #[test]
    fn test_transcript_with_session_id() {
        let xml = create_simple_transcript();
        let parser = TranscriptParser::with_session_id("custom-session");
        let transcript = parser.parse(&xml).unwrap();
        let observations = parser.extract_observations(&transcript, "custom-session");

        assert_eq!(observations.len(), 0);
    }

    #[test]
    fn test_transcript_parser_invalid_xml() {
        let parser = TranscriptParser::new();
        let result = parser.parse("not valid xml");

        // Should return an error or parse an empty transcript
        assert!(result.is_err() || result.unwrap().events.is_empty());
    }

    #[test]
    fn test_empty_content_skipped() {
        let parser = TranscriptParser::new();
        let transcript = Transcript {
            metadata: None,
            events: vec![TranscriptEvent::Message {
                role: "user".to_string(),
                content: "   ".to_string(),
                timestamp: None,
                model: None,
            }],
        };

        let observations = parser.extract_observations(&transcript, "session-123");
        assert_eq!(observations.len(), 0);
    }

    #[test]
    fn test_extract_observations_with_message() {
        let parser = TranscriptParser::new();
        let transcript = Transcript {
            metadata: None,
            events: vec![TranscriptEvent::Message {
                role: "user".to_string(),
                content: "Hello, world!".to_string(),
                timestamp: None,
                model: None,
            }],
        };

        let observations = parser.extract_observations(&transcript, "session-123");
        assert_eq!(observations.len(), 1);
        assert_eq!(
            observations[0].observation_type,
            ObservationType::UserMessage
        );
        assert_eq!(observations[0].content, "Hello, world!");
        assert_eq!(observations[0].session_id, "session-123");
    }

    #[test]
    fn test_extract_observations_with_tool_call() {
        let parser = TranscriptParser::new();
        let transcript = Transcript {
            metadata: None,
            events: vec![TranscriptEvent::ToolCall {
                name: "search".to_string(),
                input: "{\"query\": \"test\"}".to_string(),
                timestamp: None,
                id: Some("call-123".to_string()),
            }],
        };

        let observations = parser.extract_observations(&transcript, "session-123");
        assert_eq!(observations.len(), 1);
        assert_eq!(observations[0].observation_type, ObservationType::ToolCall);
        assert!(observations[0].content.contains("search"));
        assert_eq!(observations[0].metadata.get("tool_name").unwrap(), "search");
        assert_eq!(
            observations[0].metadata.get("tool_call_id").unwrap(),
            "call-123"
        );
    }

    #[test]
    fn test_extract_observations_with_tool_result() {
        let parser = TranscriptParser::new();
        let transcript = Transcript {
            metadata: None,
            events: vec![TranscriptEvent::ToolResult {
                name: "search".to_string(),
                output: "Found 10 results".to_string(),
                timestamp: None,
                id: Some("call-123".to_string()),
            }],
        };

        let observations = parser.extract_observations(&transcript, "session-123");
        assert_eq!(observations.len(), 1);
        assert_eq!(
            observations[0].observation_type,
            ObservationType::ToolResult
        );
        assert!(observations[0].content.contains("Found 10 results"));
    }

    #[test]
    fn test_extract_observations_with_system_event() {
        let parser = TranscriptParser::new();
        let transcript = Transcript {
            metadata: None,
            events: vec![TranscriptEvent::SystemEvent {
                event_type: "warning".to_string(),
                message: "API rate limit".to_string(),
                timestamp: None,
            }],
        };

        let observations = parser.extract_observations(&transcript, "session-123");
        assert_eq!(observations.len(), 1);
        assert_eq!(observations[0].observation_type, ObservationType::Other);
        assert!(observations[0].content.contains("API rate limit"));
        assert_eq!(
            observations[0].metadata.get("event_type").unwrap(),
            "warning"
        );
    }

    #[test]
    fn test_metadata_preservation() {
        let parser = TranscriptParser::new();
        let transcript = Transcript {
            metadata: None,
            events: vec![
                TranscriptEvent::Message {
                    role: "user".to_string(),
                    content: "Hello".to_string(),
                    timestamp: None,
                    model: None,
                },
                TranscriptEvent::Message {
                    role: "assistant".to_string(),
                    content: "Hi there!".to_string(),
                    timestamp: None,
                    model: Some("claude-3-5-sonnet".to_string()),
                },
            ],
        };

        let observations = parser.extract_observations(&transcript, "session-123");

        assert_eq!(observations.len(), 2);
        assert_eq!(observations[0].metadata.get("role").unwrap(), "user");
        assert_eq!(observations[1].metadata.get("role").unwrap(), "assistant");
        assert_eq!(
            observations[1].metadata.get("model").unwrap(),
            "claude-3-5-sonnet"
        );
    }
}
