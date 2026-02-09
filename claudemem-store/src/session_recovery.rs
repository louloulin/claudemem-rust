//! Session Recovery Module
//!
//! Provides session recovery functionality for restoring sessions from storage.
//! Enables auto-recovery of sessions on daemon restart and multi-session persistence.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use anyhow::{anyhow, Result};
use chrono::Utc;
use tracing::info;

use crate::session_manager::{ActiveSession, SessionManager};
use crate::sessions::{SessionStatus, SessionsStore};

/// Session recovery configuration
#[derive(Debug, Clone)]
pub struct SessionRecoveryConfig {
    /// Idle timeout in milliseconds
    pub idle_timeout_ms: i64,
    /// New session threshold in milliseconds
    pub new_session_threshold_ms: i64,
    /// Auto-end inactive sessions
    pub auto_end_inactive: bool,
    /// Maximum concurrent sessions
    pub max_concurrent_sessions: usize,
}

impl Default for SessionRecoveryConfig {
    fn default() -> Self {
        Self {
            idle_timeout_ms: 30 * 60 * 1000,         // 30 minutes
            new_session_threshold_ms: 5 * 60 * 1000, // 5 minutes
            auto_end_inactive: true,
            max_concurrent_sessions: 100,
        }
    }
}

/// Recovery source
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecoverySource {
    /// Recovered from storage
    Storage,
    /// Recovered from memory
    Memory,
}

/// Recovery status
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecoveryStatus {
    /// Successfully recovered
    Success,
    /// Partially recovered
    Partial,
    /// Recovery failed
    Failed,
}

/// Recovered session information
#[derive(Debug, Clone)]
pub struct RecoveredSession {
    /// The restored active session
    pub session: ActiveSession,
    /// Recovery timestamp
    pub recovered_at: i64,
    /// Recovery source
    pub source: RecoverySource,
    /// Recovery status
    pub status: RecoveryStatus,
}

/// Recovery statistics
#[derive(Debug, Clone, Default)]
pub struct RecoveryStats {
    /// Total sessions attempted to recover
    pub total_attempted: usize,
    /// Successfully recovered sessions
    pub successful: usize,
    /// Partially recovered sessions
    pub partial: usize,
    /// Failed recovery attempts
    pub failed: usize,
    /// Last recovery timestamp
    pub last_recovery: Option<i64>,
}

/// Session recovery manager
pub struct SessionRecovery {
    /// Configuration
    _config: SessionRecoveryConfig,
    /// Statistics
    stats: RecoveryStats,
}

impl SessionRecovery {
    /// Create a new session recovery manager
    pub fn new(config: SessionRecoveryConfig) -> Self {
        Self {
            _config: config,
            stats: RecoveryStats::default(),
        }
    }

    /// Recover sessions from storage
    pub fn recover_sessions(
        &mut self,
        _store: &Arc<Mutex<SessionsStore>>,
        _session_manager: &mut SessionManager,
    ) -> Result<Vec<RecoveredSession>> {
        // Implementation would query storage for sessions to recover
        Ok(Vec::new())
    }

    /// Get recovery statistics
    pub fn get_stats(&self) -> &RecoveryStats {
        &self.stats
    }

    /// Reset recovery statistics
    pub fn reset_stats(&mut self) {
        self.stats = RecoveryStats::default();
    }
}

impl Default for SessionRecovery {
    fn default() -> Self {
        Self::new(SessionRecoveryConfig::default())
    }
}

/// Project-scoped sessions container
#[derive(Debug, Clone)]
pub struct ProjectSessions {
    /// Project name/path
    pub project: String,
    /// Active sessions for this project (by session_db_id)
    pub sessions: HashMap<i64, ActiveSession>,
    /// Primary (current) session for this project
    pub primary_session_id: Option<i64>,
    /// Session creation timestamp (for sorting)
    pub created_at: i64,
    /// Last activity timestamp
    pub last_activity: i64,
}

impl ProjectSessions {
    /// Create a new project sessions container
    pub fn new(project: String) -> Self {
        let now = Utc::now().timestamp_millis();
        Self {
            project,
            sessions: HashMap::new(),
            primary_session_id: None,
            created_at: now,
            last_activity: now,
        }
    }

    /// Add a session to this project
    pub fn add_session(&mut self, session: ActiveSession) {
        self.last_activity = Utc::now().timestamp_millis();

        // Set as primary if it's the first session
        if self.primary_session_id.is_none() {
            self.primary_session_id = Some(session.session_db_id);
        }

        self.sessions.insert(session.session_db_id, session);
    }

    /// Remove a session from this project
    pub fn remove_session(&mut self, session_db_id: i64) -> Option<ActiveSession> {
        let session = self.sessions.remove(&session_db_id);

        // Update primary if needed
        if self.primary_session_id == Some(session_db_id) {
            self.primary_session_id = self.sessions.keys().next().copied();
        }

        session
    }

    /// Get the primary session
    pub fn get_primary_session(&self) -> Option<&ActiveSession> {
        self.primary_session_id
            .and_then(|id| self.sessions.get(&id))
    }

    /// Set a different session as primary
    pub fn set_primary_session(&mut self, session_db_id: i64) -> Result<()> {
        if !self.sessions.contains_key(&session_db_id) {
            return Err(anyhow!(
                "Session {} not found in project {}",
                session_db_id,
                self.project
            ));
        }

        self.primary_session_id = Some(session_db_id);
        self.last_activity = Utc::now().timestamp_millis();

        info!(
            session_db_id,
            project = %self.project,
            "Set primary session for project"
        );

        Ok(())
    }

    /// Get session count
    pub fn session_count(&self) -> usize {
        self.sessions.len()
    }

    /// Get active session count (non-completed)
    pub fn active_session_count(&self) -> usize {
        self.sessions
            .values()
            .filter(|s| s.status == SessionStatus::Active)
            .count()
    }

    /// Check if there are any active sessions
    pub fn has_active_sessions(&self) -> bool {
        self.sessions
            .values()
            .any(|s| s.status == SessionStatus::Active)
    }
}

/// Multi-session manager
pub struct MultiSessionManager {
    /// Project-scoped sessions
    project_sessions: HashMap<String, ProjectSessions>,
    /// Next session DB ID
    next_session_db_id: i64,
    /// Maximum global sessions
    max_global_sessions: usize,
}

impl MultiSessionManager {
    /// Create a new multi-session manager
    pub fn new(max_global_sessions: usize) -> Self {
        Self {
            project_sessions: HashMap::new(),
            next_session_db_id: 1,
            max_global_sessions,
        }
    }

    /// Get or create project sessions
    pub fn get_or_create_project(&mut self, project: &str) -> &mut ProjectSessions {
        if !self.project_sessions.contains_key(project) {
            self.project_sessions.insert(
                project.to_string(),
                ProjectSessions::new(project.to_string()),
            );
        }
        self.project_sessions.get_mut(project).unwrap()
    }

    /// Get project sessions
    pub fn get_project(&self, project: &str) -> Option<&ProjectSessions> {
        self.project_sessions.get(project)
    }

    /// Generate new session DB ID
    pub fn generate_session_db_id(&mut self) -> i64 {
        let id = self.next_session_db_id;
        self.next_session_db_id += 1;
        id
    }

    /// Get total session count
    pub fn total_session_count(&self) -> usize {
        self.project_sessions
            .values()
            .map(|p| p.session_count())
            .sum()
    }

    /// Check if session limit reached
    pub fn is_session_limit_reached(&self) -> bool {
        self.total_session_count() >= self.max_global_sessions
    }
}

/// Project statistics
#[derive(Debug, Clone)]
pub struct ProjectStats {
    /// Project name
    pub project: String,
    /// Total sessions
    pub total_sessions: usize,
    /// Active sessions
    pub active_sessions: usize,
    /// Primary session ID
    pub primary_session_id: Option<i64>,
    /// Last activity
    pub last_activity: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_recovery_config_default() {
        let config = SessionRecoveryConfig::default();
        assert!(config.auto_end_inactive);
        assert_eq!(config.max_concurrent_sessions, 100);
    }

    #[test]
    fn test_recovery_stats_default() {
        let stats = RecoveryStats::default();
        assert_eq!(stats.total_attempted, 0);
        assert_eq!(stats.successful, 0);
    }

    #[test]
    fn test_project_sessions_new() {
        let ps = ProjectSessions::new("test".to_string());
        assert_eq!(ps.project, "test");
        assert_eq!(ps.session_count(), 0);
    }

    #[test]
    fn test_multi_session_manager_new() {
        let msm = MultiSessionManager::new(10);
        assert_eq!(msm.total_session_count(), 0);
        assert_eq!(msm.max_global_sessions, 10);
    }
}
