//! Session Manager
//!
//! Provides high-level session management functionality:
//! - Automatic session creation and detection
//! - Session lifecycle management (active, completed, failed)
//! - Multi-session support with concurrent management
//! - Session recovery and restoration
//! - Event-driven queue notifications
//!
//! This module is the Rust implementation equivalent to TypeScript's
//! `services/worker/SessionManager.ts`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use anyhow::{anyhow, Result};
use chrono::Utc;
use tracing::{debug, info, warn};

use claudemem_core::Session;

use crate::sessions::{SessionStatus, SessionsStore};

/// Maximum idle time before auto-ending a session (30 minutes)
const SESSION_IDLE_TIMEOUT_MS: i64 = 30 * 60 * 1000;

/// Minimum time between prompts to consider a new session (5 minutes)
const NEW_SESSION_THRESHOLD_MS: i64 = 5 * 60 * 1000;

/// Active session tracking
#[derive(Debug, Clone)]
pub struct ActiveSession {
    /// The underlying session
    pub session: Session,
    /// Database row ID
    pub session_db_id: i64,
    /// Content session ID (from Claude Code)
    pub content_session_id: String,
    /// Memory session ID (from SDK)
    pub memory_session_id: Option<String>,
    /// Current project
    pub project: String,
    /// Current user prompt
    pub user_prompt: String,
    /// Last prompt number
    pub last_prompt_number: i32,
    /// Session start time
    pub start_time: i64,
    /// Last activity timestamp
    pub last_activity: i64,
    /// Pending messages queue
    pub pending_messages: Vec<PendingMessage>,
    pub cumulative_input_tokens: i64,
    /// Cumulative output tokens
    pub cumulative_output_tokens: i64,
    /// Current status
    pub status: SessionStatus,
}

/// Pending message types
#[derive(Debug, Clone)]
pub enum PendingMessage {
    /// Observation to process
    Observation {
        id: String,
        tool_name: String,
        tool_input: String,
        tool_response: String,
        prompt_number: i32,
        cwd: String,
    },
    /// Summarize request
    Summarize {
        id: String,
        last_assistant_message: Option<String>,
    },
}

/// Session manager events
#[derive(Debug, Clone)]
pub enum SessionEvent {
    /// New message available
    MessageAvailable { session_db_id: i64 },
    /// Session ended
    SessionEnded { session_db_id: i64 },
    /// Session failed
    SessionFailed { session_db_id: i64, error: String },
    /// Activity detected
    Activity { session_db_id: i64 },
}

/// Session manager configuration
#[derive(Debug, Clone)]
pub struct SessionManagerConfig {
    /// Idle timeout in milliseconds
    pub idle_timeout_ms: i64,
    /// New session threshold in milliseconds
    pub new_session_threshold_ms: i64,
    /// Auto-end inactive sessions
    pub auto_end_inactive: bool,
    /// Maximum concurrent sessions
    pub max_concurrent_sessions: usize,
}

impl Default for SessionManagerConfig {
    fn default() -> Self {
        Self {
            idle_timeout_ms: SESSION_IDLE_TIMEOUT_MS,
            new_session_threshold_ms: NEW_SESSION_THRESHOLD_MS,
            auto_end_inactive: true,
            max_concurrent_sessions: 100,
        }
    }
}

/// Session manager - the main orchestrator for session lifecycle
pub struct SessionManager {
    /// Configuration
    config: SessionManagerConfig,
    /// Active sessions (in-memory)
    active_sessions: HashMap<i64, ActiveSession>,
    /// Underlying store
    store: Arc<Mutex<SessionsStore>>,
}

impl SessionManager {
    /// Create a new session manager
    pub fn new(config: SessionManagerConfig, store: Arc<Mutex<SessionsStore>>) -> Self {
        Self {
            config,
            active_sessions: HashMap::new(),
            store,
        }
    }

    /// Initialize a new session or return existing one
    pub fn initialize_session(
        &mut self,
        session_db_id: i64,
        content_session_id: String,
        project: String,
        user_prompt: String,
    ) -> Result<&ActiveSession> {
        // Check if already active
        if self.active_sessions.contains_key(&session_db_id) {
            debug!(
                session_db_id,
                content_session_id = %content_session_id,
                "Returning cached active session"
            );
            return Ok(self.active_sessions.get(&session_db_id).unwrap());
        }

        // Get or create session in store
        let session_id = {
            let mut store = self.store.lock().unwrap();
            store.create_or_get(
                content_session_id.clone(),
                project.clone(),
                user_prompt.clone(),
            )?
        };

        // Get the stored session details
        let stored_session = {
            let store = self.store.lock().unwrap();
            store.get(&session_id).cloned()
        }
        .ok_or_else(|| anyhow!("Session not found after creation: {}", session_id))?;

        // Create active session
        let now = Utc::now().timestamp_millis();
        let active_session = ActiveSession {
            session: stored_session.session.clone(),
            session_db_id,
            content_session_id: content_session_id.clone(),
            memory_session_id: None, // Fresh start - SDK will capture
            project: project.clone(),
            user_prompt: user_prompt.clone(),
            last_prompt_number: 0,
            start_time: now,
            last_activity: now,
            pending_messages: Vec::new(),
            cumulative_input_tokens: 0,
            cumulative_output_tokens: 0,
            status: SessionStatus::Active,
        };

        info!(
            session_db_id,
            content_session_id = %content_session_id,
            project = %project,
            "Session initialized"
        );

        self.active_sessions.insert(session_db_id, active_session);

        Ok(self.active_sessions.get(&session_db_id).unwrap())
    }

    /// Get an active session
    pub fn get_session(&self, session_db_id: i64) -> Option<&ActiveSession> {
        self.active_sessions.get(&session_db_id)
    }

    /// End a session
    pub fn end_session(&mut self, session_db_id: i64) -> Result<()> {
        let session = self
            .active_sessions
            .get_mut(&session_db_id)
            .ok_or_else(|| anyhow!("Session not found: {}", session_db_id))?;

        // End in store
        {
            let mut store = self.store.lock().unwrap();
            store.end_session(&session.session.id)?;
        }

        // Update status
        session.status = SessionStatus::Completed;

        // Log the event
        info!(session_db_id, "Session ended event");

        info!(
            session_db_id,
            duration_sec = (Utc::now().timestamp_millis() - session.start_time) / 1000,
            "Session ended"
        );

        // Remove from active sessions
        self.active_sessions.remove(&session_db_id);

        Ok(())
    }

    /// Delete a session (abort and cleanup)
    pub async fn delete_session(&mut self, session_db_id: i64) -> Result<()> {
        let session = self
            .active_sessions
            .remove(&session_db_id)
            .ok_or_else(|| anyhow!("Session not found: {}", session_db_id))?;

        let duration = Utc::now().timestamp_millis() - session.start_time;

        // Log the delete event
        info!(session_db_id, "Session deleted");

        info!(
            session_db_id,
            duration_sec = duration / 1000,
            project = %session.project,
            "Session deleted successfully"
        );

        Ok(())
    }

    /// Get active session count
    pub fn get_active_session_count(&self) -> usize {
        self.active_sessions.len()
    }

    /// Get all active sessions
    pub fn get_all_active_sessions(&self) -> &HashMap<i64, ActiveSession> {
        &self.active_sessions
    }

    /// Update memory session ID for an active session
    pub fn update_memory_session_id(
        &mut self,
        session_db_id: i64,
        memory_session_id: String,
    ) -> Result<()> {
        let session = self
            .active_sessions
            .get_mut(&session_db_id)
            .ok_or_else(|| anyhow!("Session not found: {}", session_db_id))?;

        session.memory_session_id = Some(memory_session_id.clone());
        session.session.memory_session_id = Some(memory_session_id.clone());

        // Also update in store
        let mut store = self.store.lock().unwrap();
        let content_session_id = session.content_session_id.clone();
        let _ = store.update_memory_session_id(&content_session_id, memory_session_id.clone());

        debug!(
            session_db_id,
            memory_session_id = %memory_session_id,
            "Updated memory session ID"
        );

        Ok(())
    }

    /// Queue an observation for a session
    pub fn queue_observation(
        &mut self,
        session_db_id: i64,
        tool_name: String,
        tool_input: String,
        tool_response: String,
        prompt_number: i32,
        cwd: String,
    ) -> Result<()> {
        let session = self
            .active_sessions
            .get_mut(&session_db_id)
            .ok_or_else(|| anyhow!("Session not found: {}", session_db_id))?;

        let message = PendingMessage::Observation {
            id: format!("obs-{}-{}", session_db_id, session.pending_messages.len()),
            tool_name,
            tool_input,
            tool_response,
            prompt_number,
            cwd,
        };

        session.pending_messages.push(message.clone());
        session.last_activity = Utc::now().timestamp_millis();
        session.last_prompt_number = prompt_number;

        info!(
            session_db_id,
            queue_depth = session.pending_messages.len(),
            "Queued observation"
        );

        Ok(())
    }

    /// Queue a summarize request
    pub fn queue_summarize(
        &mut self,
        session_db_id: i64,
        last_assistant_message: Option<String>,
    ) -> Result<()> {
        let session = self
            .active_sessions
            .get_mut(&session_db_id)
            .ok_or_else(|| anyhow!("Session not found: {}", session_db_id))?;

        let message = PendingMessage::Summarize {
            id: format!("sum-{}-{}", session_db_id, session.pending_messages.len()),
            last_assistant_message,
        };

        session.pending_messages.push(message.clone());
        session.last_activity = Utc::now().timestamp_millis();

        info!(
            session_db_id,
            queue_depth = session.pending_messages.len(),
            "Queued summarize request"
        );

        Ok(())
    }

    /// Get and clear pending messages for a session
    pub fn drain_pending_messages(&mut self, session_db_id: i64) -> Result<Vec<PendingMessage>> {
        let session = self
            .active_sessions
            .get_mut(&session_db_id)
            .ok_or_else(|| anyhow!("Session not found: {}", session_db_id))?;

        let messages = std::mem::take(&mut session.pending_messages);
        Ok(messages)
    }

    /// Update session activity timestamp
    pub fn touch_session(&mut self, session_db_id: i64) -> Result<()> {
        let session = self
            .active_sessions
            .get_mut(&session_db_id)
            .ok_or_else(|| anyhow!("Session not found: {}", session_db_id))?;

        session.last_activity = Utc::now().timestamp_millis();
        Ok(())
    }

    /// Check for idle sessions and end them
    pub fn check_idle_sessions(&mut self) -> Vec<i64> {
        let now = Utc::now().timestamp_millis();
        let idle_threshold = self.config.idle_timeout_ms;

        let idle_sessions: Vec<i64> = self
            .active_sessions
            .iter()
            .filter(|(_, session)| now - session.last_activity > idle_threshold)
            .map(|(id, _)| *id)
            .collect();

        for session_db_id in &idle_sessions {
            if let Err(e) = self.end_session(*session_db_id) {
                warn!(
                    session_db_id,
                    error = %e,
                    "Failed to end idle session"
                );
            }
        }

        idle_sessions
    }

    /// Detect if a new session should be created based on project and timing
    pub fn should_create_new_session(&self, project: &str, last_session_time: Option<i64>) -> bool {
        // No previous session - definitely create new
        let last_time = match last_session_time {
            Some(t) => t,
            None => return true,
        };

        // Check if project has any active sessions
        let project_has_active = self
            .active_sessions
            .values()
            .any(|s| s.project == project && s.status == SessionStatus::Active);

        // If project has active session, continue it
        if project_has_active {
            return false;
        }

        // Check time threshold
        let now = Utc::now().timestamp_millis();
        let time_since_last = now - last_time;

        // If enough time has passed, create new session
        time_since_last > self.config.new_session_threshold_ms
    }

    /// Get recent sessions for a project (for session recovery)
    pub fn get_recent_sessions_for_project(
        &self,
        project: &str,
        limit: usize,
    ) -> Vec<&ActiveSession> {
        let mut sessions: Vec<&ActiveSession> = self
            .active_sessions
            .values()
            .filter(|s| s.project == project)
            .collect();

        // Sort by start time descending
        sessions.sort_by_key(|a| std::cmp::Reverse(a.start_time));
        sessions.truncate(limit);
        sessions
    }

    /// Shutdown all sessions gracefully
    pub async fn shutdown_all(&mut self) -> Result<()> {
        let session_ids: Vec<i64> = self.active_sessions.keys().cloned().collect();

        info!(count = session_ids.len(), "Shutting down all sessions");

        for session_db_id in session_ids {
            if let Err(e) = self.delete_session(session_db_id).await {
                warn!(
                    session_db_id,
                    error = %e,
                    "Error during session shutdown"
                );
            }
        }

        Ok(())
    }
}

impl Default for SessionManager {
    fn default() -> Self {
        let store = Arc::new(Mutex::new(SessionsStore::new()));
        Self::new(SessionManagerConfig::default(), store)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_manager_new() {
        let manager = SessionManager::default();
        assert_eq!(manager.get_active_session_count(), 0);
    }

    #[test]
    fn test_initialize_session() {
        let mut manager = SessionManager::default();

        let session = manager
            .initialize_session(
                1,
                "content-123".to_string(),
                "test-project".to_string(),
                "Test prompt".to_string(),
            )
            .unwrap();

        assert_eq!(session.session_db_id, 1);
        assert_eq!(session.content_session_id, "content-123");
        assert_eq!(session.project, "test-project");
        assert_eq!(manager.get_active_session_count(), 1);
    }

    #[test]
    fn test_get_session() {
        let mut manager = SessionManager::default();

        manager
            .initialize_session(
                1,
                "content-123".to_string(),
                "test-project".to_string(),
                "Test prompt".to_string(),
            )
            .unwrap();

        let session = manager.get_session(1);
        assert!(session.is_some());
        assert_eq!(session.unwrap().session_db_id, 1);

        let missing = manager.get_session(999);
        assert!(missing.is_none());
    }

    #[test]
    fn test_queue_observation() {
        let mut manager = SessionManager::default();

        manager
            .initialize_session(
                1,
                "content-123".to_string(),
                "test-project".to_string(),
                "Test prompt".to_string(),
            )
            .unwrap();

        manager
            .queue_observation(
                1,
                "tool_name".to_string(),
                "{}".to_string(),
                "response".to_string(),
                1,
                "/test".to_string(),
            )
            .unwrap();

        let session = manager.get_session(1).unwrap();
        assert_eq!(session.pending_messages.len(), 1);
    }

    #[test]
    fn test_should_create_new_session() {
        let manager = SessionManager::default();

        // No previous session - should create new
        assert!(manager.should_create_new_session("project", None));

        // Very old session - should create new
        let old_time = Utc::now().timestamp_millis() - 10 * 60 * 1000; // 10 minutes ago
        assert!(manager.should_create_new_session("project", Some(old_time)));

        // Recent session - should continue
        let recent_time = Utc::now().timestamp_millis() - 1 * 60 * 1000; // 1 minute ago
        assert!(!manager.should_create_new_session("project", Some(recent_time)));
    }
}
