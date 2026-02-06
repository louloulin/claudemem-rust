//! Session data structure

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Unique identifier for a session
pub type SessionId = String;

/// Session - represents a Claude Code session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    /// Unique identifier (format: `sess-{uuid}`)
    pub id: SessionId,

    /// Project name/path
    pub project: String,

    /// Original user prompt that started the session
    pub user_prompt: String,

    /// Session start time
    pub started_at: DateTime<Utc>,

    /// Session end time (None if active)
    pub ended_at: Option<DateTime<Utc>>,

    /// Number of observations in this session
    pub observation_count: usize,

    /// Memory session ID from Claude Agent SDK
    pub memory_session_id: Option<String>,
}

impl Session {
    /// Create a new session
    pub fn new(project: String, user_prompt: String) -> Self {
        Self {
            id: Self::generate_id(),
            project,
            user_prompt,
            started_at: Utc::now(),
            ended_at: None,
            observation_count: 0,
            memory_session_id: None,
        }
    }

    /// Generate a unique session ID
    ///
    /// Format: `sess-{uuid}`
    pub fn generate_id() -> SessionId {
        format!("sess-{}", Uuid::new_v4())
    }

    /// Mark session as ended
    pub fn end(&mut self) {
        self.ended_at = Some(Utc::now());
    }

    /// Check if session is active
    pub fn is_active(&self) -> bool {
        self.ended_at.is_none()
    }

    /// Increment observation count
    pub fn increment_observation_count(&mut self) {
        self.observation_count += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_creation() {
        let session = Session::new(
            "/path/to/project".to_string(),
            "Build a feature".to_string(),
        );

        assert!(session.id.starts_with("sess-"));
        assert_eq!(session.project, "/path/to/project");
        assert_eq!(session.user_prompt, "Build a feature");
        assert!(session.is_active());
        assert_eq!(session.observation_count, 0);
    }

    #[test]
    fn test_session_end() {
        let mut session = Session::new(
            "myproject".to_string(),
            "Test session".to_string(),
        );

        assert!(session.is_active());

        session.end();
        assert!(!session.is_active());
        assert!(session.ended_at.is_some());
    }

    #[test]
    fn test_observation_count() {
        let mut session = Session::new(
            "myproject".to_string(),
            "Test session".to_string(),
        );

        assert_eq!(session.observation_count, 0);

        session.increment_observation_count();
        assert_eq!(session.observation_count, 1);

        session.increment_observation_count();
        session.increment_observation_count();
        assert_eq!(session.observation_count, 3);
    }
}
