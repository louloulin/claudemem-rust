//! Sessions Store
//!
//! Provides storage and retrieval for sessions with:
//! - Session lifecycle management (create, update, end)
//! - Project-scoped queries
//! - Active/inactive session filtering
//! - Memory session ID tracking
//! - Time-based queries

use anyhow::Result;
use claudemem_core::Session;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Session status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionStatus {
    /// Session is currently active
    Active,
    /// Session has completed
    Completed,
    /// Session failed
    Failed,
}

/// Session query filter
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SessionFilter {
    /// Filter by project
    pub project: Option<String>,
    /// Filter by status
    pub status: Option<SessionStatus>,
    /// Minimum start time (epoch milliseconds)
    pub min_start_epoch: Option<i64>,
    /// Maximum start time (epoch milliseconds)
    pub max_start_epoch: Option<i64>,
    /// Memory session ID filter
    pub memory_session_id: Option<String>,
}

/// Session query options
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct SessionQueryOptions {
    /// Order by start time descending
    pub order_desc: bool,
    /// Limit results
    pub limit: Option<usize>,
    /// Include ended sessions
    pub include_ended: bool,
}

impl Default for SessionQueryOptions {
    fn default() -> Self {
        Self {
            order_desc: true,
            limit: None,
            include_ended: true,
        }
    }
}

/// Session with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredSession {
    /// The session data
    pub session: Session,
    /// Database row ID (for compatibility)
    pub row_id: Option<i64>,
    /// Content session ID (from Claude Code hook context)
    pub content_session_id: Option<String>,
    /// Worker port (if applicable)
    pub worker_port: Option<i32>,
    /// Prompt counter
    pub prompt_counter: i32,
    /// Status
    pub status: SessionStatus,
    /// Creation timestamp (ISO string)
    pub created_at: String,
    /// Creation timestamp (epoch milliseconds)
    pub created_at_epoch: i64,
    /// Completion timestamp (epoch milliseconds)
    pub completed_at_epoch: Option<i64>,
}

/// Sessions store
pub struct SessionsStore {
    // In the .cmem file format, sessions are stored in the data segments
    // For now, we'll use an in-memory HashMap
    sessions: HashMap<String, StoredSession>,
    by_project: HashMap<String, Vec<String>>,
    by_content_session: HashMap<String, String>, // content_session_id -> session_id
    by_memory_session: HashMap<String, String>,  // memory_session_id -> session_id
}

impl SessionsStore {
    /// Create a new sessions store
    pub fn new() -> Self {
        Self {
            sessions: HashMap::new(),
            by_project: HashMap::new(),
            by_content_session: HashMap::new(),
            by_memory_session: HashMap::new(),
        }
    }

    /// Create or get a session (idempotent)
    /// If content_session_id exists, returns existing session ID
    /// Otherwise creates new session and returns new session ID
    pub fn create_or_get(
        &mut self,
        content_session_id: String,
        project: String,
        user_prompt: String,
    ) -> Result<String> {
        // Check if session already exists
        if let Some(session_id) = self.by_content_session.get(&content_session_id) {
            return Ok(session_id.clone());
        }

        // Create new session
        let session = Session::new(project.clone(), user_prompt);
        let session_id = session.id.clone();
        let created_at = session.started_at.to_rfc3339();
        let created_at_epoch = session.started_at.timestamp_millis();

        let stored = StoredSession {
            session,
            row_id: None,
            content_session_id: Some(content_session_id.clone()),
            worker_port: None,
            prompt_counter: 0,
            status: SessionStatus::Active,
            created_at,
            created_at_epoch,
            completed_at_epoch: None,
        };

        // Store by ID
        self.sessions.insert(session_id.clone(), stored);

        // Index by project
        self.by_project
            .entry(project)
            .or_default()
            .push(session_id.clone());

        // Index by content session ID
        self.by_content_session
            .insert(content_session_id, session_id.clone());

        Ok(session_id)
    }

    /// Insert an already-created session into the cache
    ///
    /// This is used when a session has been created externally (e.g., by FFI)
    /// and needs to be added to the in-memory cache.
    pub fn insert_session(&mut self, session: Session, project: String) -> Result<()> {
        let session_id = session.id.clone();
        let created_at = session.started_at.to_rfc3339();
        let created_at_epoch = session.started_at.timestamp_millis();

        let stored = StoredSession {
            session,
            row_id: None,
            content_session_id: Some(session_id.clone()), // Use session_id as content_session_id for FFI
            worker_port: None,
            prompt_counter: 0,
            status: SessionStatus::Active,
            created_at,
            created_at_epoch,
            completed_at_epoch: None,
        };

        // Store by ID
        self.sessions.insert(session_id.clone(), stored);

        // Index by project
        self.by_project
            .entry(project)
            .or_default()
            .push(session_id.clone());

        // Index by content session ID (same as session_id for FFI)
        self.by_content_session
            .insert(session_id.clone(), session_id.clone());

        // Index by memory session ID (same as session_id for FFI)
        self.by_memory_session
            .insert(session_id.clone(), session_id);

        Ok(())
    }

    /// Update memory session ID for a session
    pub fn update_memory_session_id(
        &mut self,
        content_session_id: &str,
        memory_session_id: String,
    ) -> Result<()> {
        if let Some(session_id) = self.by_content_session.get(content_session_id).cloned() {
            if let Some(stored) = self.sessions.get_mut(&session_id) {
                // Remove old mapping if exists
                if let Some(old_memory_id) = &stored.session.memory_session_id {
                    self.by_memory_session.remove(old_memory_id);
                }
                // Update session
                stored.session.memory_session_id = Some(memory_session_id.clone());
                // Add new mapping
                self.by_memory_session.insert(memory_session_id, session_id);
                return Ok(());
            }
        }
        Err(anyhow::anyhow!("Session not found: {}", content_session_id))
    }

    /// Get a session by ID
    pub fn get(&self, id: &str) -> Option<&StoredSession> {
        self.sessions.get(id)
    }

    /// Get a session by content session ID
    pub fn get_by_content_session_id(&self, content_session_id: &str) -> Option<&StoredSession> {
        self.by_content_session
            .get(content_session_id)
            .and_then(|id| self.sessions.get(id))
    }

    /// Get a session by memory session ID
    pub fn get_by_memory_session_id(&self, memory_session_id: &str) -> Option<&StoredSession> {
        self.by_memory_session
            .get(memory_session_id)
            .and_then(|id| self.sessions.get(id))
    }

    /// Get sessions by project
    pub fn get_by_project(&self, project: &str) -> Vec<&StoredSession> {
        self.by_project
            .get(project)
            .map(|ids| ids.iter().filter_map(|id| self.sessions.get(id)).collect())
            .unwrap_or_default()
    }

    /// Get active sessions by project
    pub fn get_active_by_project(&self, project: &str) -> Vec<&StoredSession> {
        self.get_by_project(project)
            .into_iter()
            .filter(|s| s.status == SessionStatus::Active)
            .collect()
    }

    /// Query sessions with filters
    pub fn query(
        &self,
        filter: &SessionFilter,
        options: &SessionQueryOptions,
    ) -> Result<Vec<&StoredSession>> {
        let mut results: Vec<&StoredSession> = self
            .sessions
            .values()
            .filter(|s| {
                // Filter by include_ended option
                if !options.include_ended && !s.session.is_active() {
                    return false;
                }

                // Apply additional filters
                self.matches_filter(s, filter)
            })
            .collect();

        // Sort by start time
        if options.order_desc {
            results.sort_by(|a, b| b.created_at_epoch.cmp(&a.created_at_epoch));
        } else {
            results.sort_by_key(|a| a.created_at_epoch);
        }

        // Apply limit
        if let Some(limit) = options.limit {
            results.truncate(limit);
        }

        Ok(results)
    }

    /// Get recent sessions for a project
    pub fn get_recent_for_project(&self, project: &str, limit: usize) -> Vec<&StoredSession> {
        let mut sessions = self.get_by_project(project);
        sessions.sort_by_key(|s| s.created_at_epoch);
        sessions.reverse();
        sessions.truncate(limit);
        sessions
    }

    /// Get recent sessions across all projects
    pub fn get_recent(&self, limit: usize) -> Vec<&StoredSession> {
        let mut sessions: Vec<&StoredSession> = self.sessions.values().collect();
        sessions.sort_by_key(|s| s.created_at_epoch);
        sessions.reverse();
        sessions.truncate(limit);
        sessions
    }

    /// End a session
    pub fn end_session(&mut self, session_id: &str) -> Result<()> {
        if let Some(stored) = self.sessions.get_mut(session_id) {
            stored.session.end();
            stored.status = SessionStatus::Completed;
            stored.completed_at_epoch = Some(stored.session.ended_at.unwrap().timestamp_millis());
            Ok(())
        } else {
            Err(anyhow::anyhow!("Session not found: {}", session_id))
        }
    }

    /// End a session by content session ID
    pub fn end_session_by_content_id(&mut self, content_session_id: &str) -> Result<()> {
        let session_id = self
            .by_content_session
            .get(content_session_id)
            .cloned()
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "Session not found for content_session_id: {}",
                    content_session_id
                )
            })?;

        self.end_session(&session_id)
    }

    /// Increment observation count for a session
    pub fn increment_observation_count(&mut self, session_id: &str) -> Result<()> {
        if let Some(stored) = self.sessions.get_mut(session_id) {
            stored.session.increment_observation_count();
            Ok(())
        } else {
            Err(anyhow::anyhow!("Session not found: {}", session_id))
        }
    }

    /// Get all unique projects
    pub fn get_all_projects(&self) -> Vec<String> {
        let mut projects: Vec<String> = self.by_project.keys().cloned().collect();
        projects.sort();
        projects
    }

    /// Check if session matches filter
    fn matches_filter(&self, session: &StoredSession, filter: &SessionFilter) -> bool {
        // Project filter
        if let Some(project) = &filter.project {
            if &session.session.project != project {
                return false;
            }
        }

        // Status filter
        if let Some(status) = &filter.status {
            let session_status = if session.session.is_active() {
                SessionStatus::Active
            } else {
                SessionStatus::Completed
            };
            if &session_status != status {
                return false;
            }
        }

        // Start time range
        if let Some(min) = filter.min_start_epoch {
            if session.created_at_epoch < min {
                return false;
            }
        }

        if let Some(max) = filter.max_start_epoch {
            if session.created_at_epoch > max {
                return false;
            }
        }

        // Memory session ID filter
        if let Some(memory_id) = &filter.memory_session_id {
            if session.session.memory_session_id.as_ref() != Some(memory_id) {
                return false;
            }
        }

        true
    }

    /// Count sessions
    pub fn count(&self) -> usize {
        self.sessions.len()
    }

    /// Count active sessions
    pub fn count_active(&self) -> usize {
        self.sessions
            .values()
            .filter(|s| s.status == SessionStatus::Active)
            .count()
    }

    /// Count sessions by project
    pub fn count_by_project(&self, project: &str) -> usize {
        self.by_project.get(project).map(|v| v.len()).unwrap_or(0)
    }

    /// Count active sessions by project
    pub fn count_active_by_project(&self, project: &str) -> usize {
        self.get_active_by_project(project).len()
    }
}

impl Default for SessionsStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_and_get() {
        let mut store = SessionsStore::new();

        let session_id = store
            .create_or_get(
                "content_session_1".to_string(),
                "project_1".to_string(),
                "Test prompt".to_string(),
            )
            .unwrap();

        let session = store.get(&session_id).unwrap();
        assert!(session.session.id.starts_with("sess-"));
        assert_eq!(session.session.project, "project_1");
        assert_eq!(session.session.user_prompt, "Test prompt");
        assert_eq!(session.status, SessionStatus::Active);
    }

    #[test]
    fn test_idempotent_create() {
        let mut store = SessionsStore::new();

        // Create session
        let id1 = store
            .create_or_get(
                "content_session_1".to_string(),
                "project_1".to_string(),
                "Test prompt".to_string(),
            )
            .unwrap();

        // Try to create again with same content_session_id
        let id2 = store
            .create_or_get(
                "content_session_1".to_string(),
                "project_1".to_string(),
                "Different prompt".to_string(),
            )
            .unwrap();

        // Should return the same session ID
        assert_eq!(id1, id2);
        assert_eq!(store.count(), 1);
    }

    #[test]
    fn test_get_by_content_session_id() {
        let mut store = SessionsStore::new();

        store
            .create_or_get(
                "content_session_1".to_string(),
                "project_1".to_string(),
                "Test prompt".to_string(),
            )
            .unwrap();

        let session = store.get_by_content_session_id("content_session_1");
        assert!(session.is_some());
        assert_eq!(session.unwrap().session.project, "project_1");

        let session = store.get_by_content_session_id("non_existent");
        assert!(session.is_none());
    }

    #[test]
    fn test_update_memory_session_id() {
        let mut store = SessionsStore::new();

        store
            .create_or_get(
                "content_session_1".to_string(),
                "project_1".to_string(),
                "Test prompt".to_string(),
            )
            .unwrap();

        store
            .update_memory_session_id("content_session_1", "memory_session_123".to_string())
            .unwrap();

        let session = store
            .get_by_content_session_id("content_session_1")
            .unwrap();
        assert_eq!(
            session.session.memory_session_id,
            Some("memory_session_123".to_string())
        );

        // Should also be accessible by memory session ID
        let session_by_mem = store.get_by_memory_session_id("memory_session_123");
        assert!(session_by_mem.is_some());
    }

    #[test]
    fn test_end_session() {
        let mut store = SessionsStore::new();

        let session_id = store
            .create_or_get(
                "content_session_1".to_string(),
                "project_1".to_string(),
                "Test prompt".to_string(),
            )
            .unwrap();

        assert!(store.get(&session_id).unwrap().session.is_active());

        store.end_session(&session_id).unwrap();

        assert!(!store.get(&session_id).unwrap().session.is_active());
        assert_eq!(
            store.get(&session_id).unwrap().status,
            SessionStatus::Completed
        );
    }

    #[test]
    fn test_get_by_project() {
        let mut store = SessionsStore::new();

        store
            .create_or_get(
                "content_1".to_string(),
                "project_1".to_string(),
                "Prompt 1".to_string(),
            )
            .unwrap();

        store
            .create_or_get(
                "content_2".to_string(),
                "project_1".to_string(),
                "Prompt 2".to_string(),
            )
            .unwrap();

        store
            .create_or_get(
                "content_3".to_string(),
                "project_2".to_string(),
                "Prompt 3".to_string(),
            )
            .unwrap();

        let project1_sessions = store.get_by_project("project_1");
        assert_eq!(project1_sessions.len(), 2);

        let project2_sessions = store.get_by_project("project_2");
        assert_eq!(project2_sessions.len(), 1);
    }

    #[test]
    fn test_count() {
        let mut store = SessionsStore::new();

        assert_eq!(store.count(), 0);
        assert_eq!(store.count_active(), 0);

        let session_id = store
            .create_or_get(
                "content_1".to_string(),
                "project_1".to_string(),
                "Prompt 1".to_string(),
            )
            .unwrap();

        assert_eq!(store.count(), 1);
        assert_eq!(store.count_active(), 1);
        assert_eq!(store.count_by_project("project_1"), 1);
        assert_eq!(store.count_active_by_project("project_1"), 1);

        // End the session
        store.end_session(&session_id).unwrap();

        assert_eq!(store.count(), 1);
        assert_eq!(store.count_active(), 0);
        assert_eq!(store.count_active_by_project("project_1"), 0);
    }
}
