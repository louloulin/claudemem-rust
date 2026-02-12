//! Unified Session ID Management
//!
//! Solves the problem of having three different Session ID systems:
//! 1. content_session_id - Claude Code's session ID
//! 2. memory_session_id - SDK Agent's session ID
//! 3. session_db_id - Database primary key ID
//!
//! Solution: Single UUID with external mapping for compatibility

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

/// Unified Session ID - single source of truth
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct UnifiedSessionId(String);

impl UnifiedSessionId {
    /// Generate a new unified session ID
    ///
    /// Format: `sess-{uuid}`
    pub fn new() -> Self {
        Self(format!("sess-{}", Uuid::new_v4()))
    }

    /// Create from existing string (for loading from storage)
    pub fn from_string(s: String) -> Result<Self, SessionIdError> {
        if s.starts_with("sess-") && s.len() == 41 {
            // Validate UUID format
            let uuid_str = &s[5..];
            if Uuid::parse_str(uuid_str).is_ok() {
                Ok(Self(s))
            } else {
                Err(SessionIdError::InvalidFormat(s))
            }
        } else {
            Err(SessionIdError::InvalidFormat(s))
        }
    }

    /// Get string representation
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Convert to string
    pub fn into_string(self) -> String {
        self.0
    }
}

impl Default for UnifiedSessionId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for UnifiedSessionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// External ID types for compatibility
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ExternalId {
    /// Claude Code content session ID
    ContentSessionId(String),

    /// SDK Agent memory session ID
    MemorySessionId(String),

    /// Database integer ID
    DatabaseId(i64),
}

/// Session ID Manager - handles ID translation and mapping
#[derive(Debug, Clone)]
pub struct SessionIdManager {
    /// Map unified ID to external IDs
    mappings: Arc<RwLock<HashMap<UnifiedSessionId, ExternalIdMappings>>>,
}

/// External ID mappings for a session
#[derive(Debug, Clone, Serialize, Deserialize)]
struct ExternalIdMappings {
    /// Claude Code content session ID (optional)
    content_session_id: Option<String>,

    /// SDK Agent memory session ID (optional)
    memory_session_id: Option<String>,

    /// Database integer ID (assigned on first storage)
    db_id: Option<i64>,
}

impl Default for ExternalIdMappings {
    fn default() -> Self {
        Self {
            content_session_id: None,
            memory_session_id: None,
            db_id: None,
        }
    }
}

impl SessionIdManager {
    /// Create a new Session ID manager
    pub fn new() -> Self {
        Self {
            mappings: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Create a new session with unified ID
    pub async fn create_session(&self) -> UnifiedSessionId {
        let id = UnifiedSessionId::new();
        let mut mappings = self.mappings.write().await;
        mappings.insert(id.clone(), ExternalIdMappings::default());
        id
    }

    /// Register an existing session
    pub async fn register_session(&self, unified_id: UnifiedSessionId) {
        let mut mappings = self.mappings.write().await;
        mappings.entry(unified_id).or_insert_with(ExternalIdMappings::default);
    }

    /// Map content session ID to unified ID
    pub async fn map_content_session(&self, unified_id: &UnifiedSessionId, content_id: String) {
        let mut mappings = self.mappings.write().await;
        if let Some(mapping) = mappings.get_mut(unified_id) {
            mapping.content_session_id = Some(content_id);
        }
    }

    /// Map memory session ID to unified ID
    pub async fn map_memory_session(&self, unified_id: &UnifiedSessionId, memory_id: String) {
        let mut mappings = self.mappings.write().await;
        if let Some(mapping) = mappings.get_mut(unified_id) {
            mapping.memory_session_id = Some(memory_id);
        }
    }

    /// Map database ID to unified ID
    pub async fn map_database_id(&self, unified_id: &UnifiedSessionId, db_id: i64) {
        let mut mappings = self.mappings.write().await;
        if let Some(mapping) = mappings.get_mut(unified_id) {
            mapping.db_id = Some(db_id);
        }
    }

    /// Get unified ID from content session ID
    pub async fn get_from_content_id(&self, content_id: &str) -> Option<UnifiedSessionId> {
        let mappings = self.mappings.read().await;
        mappings.iter()
            .find(|(_, m)| m.content_session_id.as_deref() == Some(content_id))
            .map(|(id, _)| id.clone())
    }

    /// Get unified ID from memory session ID
    pub async fn get_from_memory_id(&self, memory_id: &str) -> Option<UnifiedSessionId> {
        let mappings = self.mappings.read().await;
        mappings.iter()
            .find(|(_, m)| m.memory_session_id.as_deref() == Some(memory_id))
            .map(|(id, _)| id.clone())
    }

    /// Get unified ID from database ID
    pub async fn get_from_db_id(&self, db_id: i64) -> Option<UnifiedSessionId> {
        let mappings = self.mappings.read().await;
        mappings.iter()
            .find(|(_, m)| m.db_id == Some(db_id))
            .map(|(id, _)| id.clone())
    }

    /// Get external IDs for a unified ID
    pub async fn get_external_ids(&self, unified_id: &UnifiedSessionId) -> Option<ExternalIdInfo> {
        let mappings = self.mappings.read().await;
        mappings.get(unified_id).map(|m| ExternalIdInfo {
            content_session_id: m.content_session_id.clone(),
            memory_session_id: m.memory_session_id.clone(),
            db_id: m.db_id,
        })
    }

    /// Remove session mapping
    pub async fn remove_session(&self, unified_id: &UnifiedSessionId) {
        let mut mappings = self.mappings.write().await;
        mappings.remove(unified_id);
    }

    /// Get all active session IDs
    pub async fn get_all_sessions(&self) -> Vec<UnifiedSessionId> {
        let mappings = self.mappings.read().await;
        mappings.keys().cloned().collect()
    }

    /// Get session count
    pub async fn session_count(&self) -> usize {
        let mappings = self.mappings.read().await;
        mappings.len()
    }
}

impl Default for SessionIdManager {
    fn default() -> Self {
        Self::new()
    }
}

/// External ID information for a session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalIdInfo {
    pub content_session_id: Option<String>,
    pub memory_session_id: Option<String>,
    pub db_id: Option<i64>,
}

/// Session ID errors
#[derive(Debug, thiserror::Error)]
pub enum SessionIdError {
    #[error("Invalid session ID format: {0}")]
    InvalidFormat(String),

    #[error("Session not found: {0}")]
    NotFound(String),

    #[error("Duplicate external ID: {0}")]
    DuplicateExternalId(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unified_session_id_creation() {
        let id = UnifiedSessionId::new();
        assert!(id.as_str().starts_with("sess-"));
        assert_eq!(id.as_str().len(), 41);
    }

    #[test]
    fn test_unified_session_id_from_string() {
        let id = UnifiedSessionId::new();
        let id_str = id.as_str().to_string();

        let parsed = UnifiedSessionId::from_string(id_str).unwrap();
        assert_eq!(id, parsed);
    }

    #[test]
    fn test_unified_session_id_invalid_format() {
        let result = UnifiedSessionId::from_string("invalid-id".to_string());
        assert!(result.is_err());

        let result = UnifiedSessionId::from_string("sess-invalid-uuid".to_string());
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_session_id_manager_create() {
        let manager = SessionIdManager::new();
        let id = manager.create_session().await;

        assert!(manager.get_external_ids(&id).await.is_some());
    }

    #[tokio::test]
    async fn test_session_id_manager_mapping() {
        let manager = SessionIdManager::new();
        let unified_id = manager.create_session().await;

        // Map content session ID
        manager.map_content_session(&unified_id, "content-123".to_string()).await;

        // Map memory session ID
        manager.map_memory_session(&unified_id, "memory-456".to_string()).await;

        // Map database ID
        manager.map_database_id(&unified_id, 789).await;

        // Verify mapping
        let external_ids = manager.get_external_ids(&unified_id).await.unwrap();
        assert_eq!(external_ids.content_session_id, Some("content-123".to_string()));
        assert_eq!(external_ids.memory_session_id, Some("memory-456".to_string()));
        assert_eq!(external_ids.db_id, Some(789));
    }

    #[tokio::test]
    async fn test_session_id_manager_reverse_lookup() {
        let manager = SessionIdManager::new();
        let unified_id = manager.create_session().await;

        manager.map_content_session(&unified_id, "content-123".to_string()).await;
        manager.map_memory_session(&unified_id, "memory-456".to_string()).await;
        manager.map_database_id(&unified_id, 789).await;

        // Test reverse lookups
        let found = manager.get_from_content_id("content-123").await;
        assert_eq!(found, Some(unified_id.clone()));

        let found = manager.get_from_memory_id("memory-456").await;
        assert_eq!(found, Some(unified_id.clone()));

        let found = manager.get_from_db_id(789).await;
        assert_eq!(found, Some(unified_id));
    }

    #[tokio::test]
    async fn test_session_id_manager_remove() {
        let manager = SessionIdManager::new();
        let id = manager.create_session().await;

        assert_eq!(manager.session_count().await, 1);

        manager.remove_session(&id).await;
        assert_eq!(manager.session_count().await, 0);
    }

    #[tokio::test]
    async fn test_session_id_manager_multiple_sessions() {
        let manager = SessionIdManager::new();

        let id1 = manager.create_session().await;
        let id2 = manager.create_session().await;
        let id3 = manager.create_session().await;

        manager.map_content_session(&id1, "content-1".to_string()).await;
        manager.map_content_session(&id2, "content-2".to_string()).await;
        manager.map_content_session(&id3, "content-3".to_string()).await;

        assert_eq!(manager.session_count().await, 3);

        let sessions = manager.get_all_sessions().await;
        assert_eq!(sessions.len(), 3);
    }

    #[test]
    fn test_unified_session_id_serialization() {
        let id = UnifiedSessionId::new();
        let json = serde_json::to_string(&id).unwrap();
        let parsed: UnifiedSessionId = serde_json::from_str(&json).unwrap();
        assert_eq!(id, parsed);
    }

    #[test]
    fn test_unified_session_id_display() {
        let id = UnifiedSessionId::new();
        let display = format!("{}", id);
        assert!(display.starts_with("sess-"));
    }
}
