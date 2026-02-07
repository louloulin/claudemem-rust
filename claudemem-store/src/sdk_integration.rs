//! SDK Integration Layer for Session Management
//!
//! Provides integration with Claude SDK for session management:
//! - Session ID capture and management
//! - SDK event handling
//! - Conversation state synchronization
//! - Memory session ID tracking
//!
//! This is the Rust implementation equivalent to TypeScript's SDK integration
//! in `services/worker/SessionManager.ts`.

use std::collections::HashMap;

use chrono::Utc;
use serde::{Deserialize, Serialize};
use tracing::info;

/// SDK session information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SdkSessionInfo {
    /// SDK session ID (from Claude Agent SDK)
    pub sdk_session_id: String,
    /// Content session ID (from Claude Code)
    pub content_session_id: String,
    /// Session creation timestamp
    pub created_at: i64,
    /// Last activity timestamp
    pub last_activity: i64,
    /// Session metadata
    pub metadata: HashMap<String, String>,
}

impl SdkSessionInfo {
    /// Create new SDK session info
    pub fn new(sdk_session_id: String, content_session_id: String) -> Self {
        let now = Utc::now().timestamp_millis();
        Self {
            sdk_session_id,
            content_session_id,
            created_at: now,
            last_activity: now,
            metadata: HashMap::new(),
        }
    }

    /// Update last activity timestamp
    pub fn touch(&mut self) {
        self.last_activity = Utc::now().timestamp_millis();
    }

    /// Add metadata
    pub fn add_metadata(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.metadata.insert(key.into(), value.into());
    }

    /// Get age in milliseconds
    pub fn age_ms(&self) -> i64 {
        Utc::now().timestamp_millis() - self.created_at
    }

    /// Get idle time in milliseconds
    pub fn idle_ms(&self) -> i64 {
        Utc::now().timestamp_millis() - self.last_activity
    }
}

/// SDK session capture result
#[derive(Debug, Clone)]
pub struct SessionCaptureResult {
    /// Whether capture was successful
    pub success: bool,
    /// Session database ID
    pub session_db_id: Option<i64>,
    /// SDK session ID
    pub sdk_session_id: Option<String>,
    /// Error message (if failed)
    pub error: Option<String>,
}

impl SessionCaptureResult {
    /// Create successful result
    pub fn success(session_db_id: i64, sdk_session_id: String) -> Self {
        Self {
            success: true,
            session_db_id: Some(session_db_id),
            sdk_session_id: Some(sdk_session_id),
            error: None,
        }
    }

    /// Create failed result
    pub fn failure(error: impl Into<String>) -> Self {
        Self {
            success: false,
            session_db_id: None,
            sdk_session_id: None,
            error: Some(error.into()),
        }
    }
}

/// SDK integration configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SdkIntegrationConfig {
    /// Enable SDK session capture
    pub session_capture_enabled: bool,
    /// Session timeout in milliseconds
    pub session_timeout_ms: i64,
    /// Enable automatic session ID capture
    pub auto_capture_session_id: bool,
    /// Enable session metadata capture
    pub capture_metadata: bool,
    /// Metadata keys to capture
    pub metadata_keys: Vec<String>,
}

impl Default for SdkIntegrationConfig {
    fn default() -> Self {
        Self {
            session_capture_enabled: true,
            session_timeout_ms: 30 * 60 * 1000, // 30 minutes
            auto_capture_session_id: true,
            capture_metadata: true,
            metadata_keys: vec![
                "model".to_string(),
                "temperature".to_string(),
                "max_tokens".to_string(),
            ],
        }
    }
}

/// SDK Integration Layer
pub struct SdkIntegrationLayer {
    /// Configuration
    config: SdkIntegrationConfig,
    /// Captured SDK sessions (sdk_session_id -> info)
    sdk_sessions: HashMap<String, SdkSessionInfo>,
    /// Mapping from content_session_id to sdk_session_id
    content_to_sdk: HashMap<String, String>,
    /// Mapping from session_db_id to sdk_session_id
    db_id_to_sdk: HashMap<i64, String>,
}

impl SdkIntegrationLayer {
    /// Create a new SDK integration layer
    pub fn new(config: SdkIntegrationConfig) -> Self {
        Self {
            config,
            sdk_sessions: HashMap::new(),
            content_to_sdk: HashMap::new(),
            db_id_to_sdk: HashMap::new(),
        }
    }

    /// Capture SDK session ID
    pub fn capture_sdk_session(
        &mut self,
        sdk_session_id: String,
        content_session_id: String,
        session_db_id: Option<i64>,
    ) -> SessionCaptureResult {
        if !self.config.session_capture_enabled {
            return SessionCaptureResult::failure("Session capture is disabled");
        }

        // Check if already captured
        if let Some(existing) = self.sdk_sessions.get(&sdk_session_id) {
            info!(
                sdk_session_id = %sdk_session_id,
                "SDK session already captured, updating"
            );

            return SessionCaptureResult::success(
                session_db_id.unwrap_or(0),
                existing.sdk_session_id.clone(),
            );
        }

        // Create SDK session info
        let sdk_info = SdkSessionInfo::new(sdk_session_id.clone(), content_session_id.clone());

        // Store mappings
        self.sdk_sessions.insert(sdk_session_id.clone(), sdk_info);
        self.content_to_sdk
            .insert(content_session_id, sdk_session_id.clone());

        if let Some(db_id) = session_db_id {
            self.db_id_to_sdk.insert(db_id, sdk_session_id.clone());
        }

        info!(
            sdk_session_id = %sdk_session_id,
            session_db_id = ?session_db_id,
            "Captured SDK session"
        );

        SessionCaptureResult::success(session_db_id.unwrap_or(0), sdk_session_id)
    }

    /// Get SDK session info by SDK session ID
    pub fn get_sdk_session(&self, sdk_session_id: &str) -> Option<&SdkSessionInfo> {
        self.sdk_sessions.get(sdk_session_id)
    }

    /// Get SDK session by content session ID
    pub fn get_by_content_session(&self, content_session_id: &str) -> Option<&SdkSessionInfo> {
        self.content_to_sdk
            .get(content_session_id)
            .and_then(|sdk_id| self.sdk_sessions.get(sdk_id))
    }

    /// Get SDK session by database ID
    pub fn get_by_db_id(&self, session_db_id: i64) -> Option<&SdkSessionInfo> {
        self.db_id_to_sdk
            .get(&session_db_id)
            .and_then(|sdk_id| self.sdk_sessions.get(sdk_id))
    }

    /// Update SDK session activity
    pub fn touch_sdk_session(&mut self, sdk_session_id: &str) {
        if let Some(session) = self.sdk_sessions.get_mut(sdk_session_id) {
            session.touch();
        }
    }

    /// Add metadata to SDK session
    pub fn add_session_metadata(
        &mut self,
        sdk_session_id: &str,
        key: impl Into<String>,
        value: impl Into<String>,
    ) {
        if let Some(session) = self.sdk_sessions.get_mut(sdk_session_id) {
            session.add_metadata(key, value);
        }
    }

    /// Remove SDK session
    pub fn remove_sdk_session(&mut self, sdk_session_id: &str) -> Option<SdkSessionInfo> {
        let session = self.sdk_sessions.remove(sdk_session_id)?;

        // Clean up mappings
        self.content_to_sdk.retain(|_, v| v != sdk_session_id);
        self.db_id_to_sdk.retain(|_, v| v != sdk_session_id);

        info!(
            sdk_session_id = %sdk_session_id,
            "Removed SDK session"
        );

        Some(session)
    }

    /// Clean up old/inactive SDK sessions
    pub fn cleanup_old_sessions(&mut self, max_age_ms: i64) -> usize {
        let now = Utc::now().timestamp_millis();
        let to_remove: Vec<String> = self
            .sdk_sessions
            .iter()
            .filter(|(_, session)| now - session.created_at > max_age_ms)
            .map(|(id, _)| id.clone())
            .collect();

        let count = to_remove.len();

        for id in to_remove {
            self.remove_sdk_session(&id);
        }

        if count > 0 {
            info!(cleaned = count, "Cleaned up old SDK sessions");
        }

        count
    }

    /// Get all SDK sessions
    pub fn get_all_sessions(&self) -> &HashMap<String, SdkSessionInfo> {
        &self.sdk_sessions
    }

    /// Get SDK session count
    pub fn session_count(&self) -> usize {
        self.sdk_sessions.len()
    }

    /// Get SDK integration configuration
    pub fn config(&self) -> &SdkIntegrationConfig {
        &self.config
    }

    /// Update SDK integration configuration
    pub fn update_config(&mut self, config: SdkIntegrationConfig) {
        self.config = config;
        info!("Updated SDK integration configuration");
    }
}

impl Default for SdkIntegrationLayer {
    fn default() -> Self {
        Self::new(SdkIntegrationConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sdk_session_info_new() {
        let info = SdkSessionInfo::new("sdk-123".to_string(), "content-456".to_string());
        assert_eq!(info.sdk_session_id, "sdk-123");
        assert_eq!(info.content_session_id, "content-456");
        assert!(info.metadata.is_empty());
    }

    #[test]
    fn test_sdk_session_info_touch() {
        let mut info = SdkSessionInfo::new("sdk-123".to_string(), "content-456".to_string());
        let before = info.last_activity;
        std::thread::sleep(std::time::Duration::from_millis(10));
        info.touch();
        assert!(info.last_activity > before);
    }

    #[test]
    fn test_sdk_session_info_metadata() {
        let mut info = SdkSessionInfo::new("sdk-123".to_string(), "content-456".to_string());
        info.add_metadata("model", "claude-3-opus-20240229");
        info.add_metadata("temperature", "0.7");

        assert_eq!(
            info.metadata.get("model"),
            Some(&"claude-3-opus-20240229".to_string())
        );
    }

    #[test]
    fn test_sdk_integration_layer_new() {
        let layer = SdkIntegrationLayer::default();
        assert_eq!(layer.session_count(), 0);
        assert!(layer.config.session_capture_enabled);
    }

    #[test]
    fn test_capture_sdk_session() {
        let mut layer = SdkIntegrationLayer::default();

        let result =
            layer.capture_sdk_session("sdk-123".to_string(), "content-456".to_string(), Some(1));

        assert!(result.success);
        assert_eq!(result.session_db_id, Some(1));
        assert_eq!(result.sdk_session_id, Some("sdk-123".to_string()));
        assert_eq!(layer.session_count(), 1);
    }

    #[test]
    fn test_capture_disabled() {
        let mut layer = SdkIntegrationLayer::new(SdkIntegrationConfig {
            session_capture_enabled: false,
            ..Default::default()
        });

        let result =
            layer.capture_sdk_session("sdk-123".to_string(), "content-456".to_string(), None);

        assert!(!result.success);
        assert!(result.error.is_some());
        assert_eq!(layer.session_count(), 0);
    }

    #[test]
    fn test_get_sdk_session() {
        let mut layer = SdkIntegrationLayer::default();

        layer.capture_sdk_session("sdk-123".to_string(), "content-456".to_string(), Some(1));

        let session = layer.get_sdk_session("sdk-123");
        assert!(session.is_some());
        assert_eq!(session.unwrap().sdk_session_id, "sdk-123");

        let not_found = layer.get_sdk_session("nonexistent");
        assert!(not_found.is_none());
    }

    #[test]
    fn test_lookup_by_mappings() {
        let mut layer = SdkIntegrationLayer::default();

        layer.capture_sdk_session("sdk-123".to_string(), "content-456".to_string(), Some(1));

        // Lookup by content session ID
        let by_content = layer.get_by_content_session("content-456");
        assert!(by_content.is_some());

        // Lookup by DB ID
        let by_db = layer.get_by_db_id(1);
        assert!(by_db.is_some());
    }

    #[test]
    fn test_remove_sdk_session() {
        let mut layer = SdkIntegrationLayer::default();

        layer.capture_sdk_session("sdk-123".to_string(), "content-456".to_string(), Some(1));

        assert_eq!(layer.session_count(), 1);

        let removed = layer.remove_sdk_session("sdk-123");
        assert!(removed.is_some());
        assert_eq!(layer.session_count(), 0);

        // Verify all mappings are cleaned up
        assert!(layer.get_sdk_session("sdk-123").is_none());
        assert!(layer.get_by_content_session("content-456").is_none());
        assert!(layer.get_by_db_id(1).is_none());
    }

    #[test]
    fn test_cleanup_old_sessions() {
        let mut layer = SdkIntegrationLayer::default();

        // Add a session
        layer.capture_sdk_session("sdk-123".to_string(), "content-456".to_string(), Some(1));

        // Manually set creation time to be old
        if let Some(session) = layer.sdk_sessions.get_mut("sdk-123") {
            session.created_at = Utc::now().timestamp_millis() - 100000;
        }

        // Cleanup sessions older than 1 second
        let cleaned = layer.cleanup_old_sessions(1000);
        assert_eq!(cleaned, 1);
        assert_eq!(layer.session_count(), 0);
    }

    #[test]
    fn test_update_config() {
        let mut layer = SdkIntegrationLayer::default();

        let new_config = SdkIntegrationConfig {
            session_capture_enabled: false,
            session_timeout_ms: 60000,
            ..Default::default()
        };

        layer.update_config(new_config);

        assert!(!layer.config.session_capture_enabled);
        assert_eq!(layer.config.session_timeout_ms, 60000);
    }

    #[test]
    fn test_session_capture_result_helpers() {
        let success = SessionCaptureResult::success(1, "sdk-123".to_string());
        assert!(success.success);
        assert_eq!(success.session_db_id, Some(1));
        assert_eq!(success.sdk_session_id, Some("sdk-123".to_string()));
        assert!(success.error.is_none());

        let failure = SessionCaptureResult::failure("Test error");
        assert!(!failure.success);
        assert!(failure.error.is_some());
        assert!(failure.session_db_id.is_none());
    }
}
