//! FFI type definitions
//!
//! Serializable types for Node.js interop.

use napi_derive::napi;
use serde::{Deserialize, Serialize};

/// Health status of the ClaudeMem daemon
#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthStatus {
    /// Whether the daemon is running
    pub is_healthy: bool,
    /// Daemon uptime in seconds (i64 for napi compatibility)
    pub uptime: i64,
    /// Number of active sessions
    pub active_sessions: u32,
    /// Total memories stored
    pub total_memories: u32,
}

/// Observation data for capture
#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObservationData {
    /// Type of observation (tool_use, user_message, assistant_message, etc.)
    pub observation_type: String,
    /// Primary content
    pub content: String,
    /// Metadata key-value pairs
    pub metadata: Option<Vec<MetadataEntry>>,
    /// Optional vector embeddings (f64 for napi compatibility)
    pub embeddings: Option<Vec<f64>>,
}

/// Metadata entry (key-value pair)
#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetadataEntry {
    pub key: String,
    pub value: String,
}

/// Search result
#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    /// Memory ID
    pub id: String,
    /// Relevance score (0-1)
    pub score: f64,
    /// Memory content preview
    pub preview: String,
    /// Memory type
    pub memory_type: String,
    /// Tags
    pub tags: Vec<String>,
    /// Created date
    pub created: String,
}

/// Timeline entry for a session
#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineEntry {
    /// Timestamp
    pub timestamp: i64,
    /// Entry type
    pub entry_type: String,
    /// Content
    pub content: String,
    /// Associated metadata
    pub metadata: Option<Vec<MetadataEntry>>,
}

/// Memory object
#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryObject {
    /// Memory ID
    pub id: String,
    /// Memory type
    pub memory_type: String,
    /// Content
    pub content: String,
    /// Tags
    pub tags: Vec<String>,
    /// Created date
    pub created: String,
}

/// Observation object
#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObservationObject {
    /// Observation ID
    pub id: String,
    /// Timestamp (Unix milliseconds)
    pub timestamp: i64,
    /// Session ID
    pub session_id: String,
    /// Observation type
    pub observation_type: String,
    /// Content
    pub content: String,
    /// Metadata
    pub metadata: Vec<MetadataEntry>,
    /// Whether embeddings are available
    pub has_embeddings: bool,
}

/// Session object
#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionObject {
    /// Session ID
    pub id: String,
    /// Project name
    pub project: String,
    /// User prompt
    pub user_prompt: String,
    /// Started at (Unix milliseconds)
    pub started_at: i64,
    /// Ended at (Unix milliseconds, None if active)
    pub ended_at: Option<i64>,
    /// Observation count
    pub observation_count: u32,
}

/// Error object for FFI
#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FfiError {
    /// Error code
    pub code: String,
    /// Error message
    pub message: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health_status_creation() {
        let status = HealthStatus {
            is_healthy: true,
            uptime: 3600,
            active_sessions: 5,
            total_memories: 100,
        };
        assert_eq!(status.is_healthy, true);
        assert_eq!(status.uptime, 3600);
    }

    #[test]
    fn test_observation_data_with_metadata() {
        let data = ObservationData {
            observation_type: "tool_use".to_string(),
            content: "test".to_string(),
            metadata: Some(vec![MetadataEntry {
                key: "key".to_string(),
                value: "value".to_string(),
            }]),
            embeddings: Some(vec![0.1, 0.2, 0.3]),
        };
        assert!(data.metadata.is_some());
        assert!(data.embeddings.is_some());
        assert_eq!(data.metadata.unwrap().len(), 1);
    }

    #[test]
    fn test_observation_data_minimal() {
        let data = ObservationData {
            observation_type: "user_message".to_string(),
            content: "minimal".to_string(),
            metadata: None,
            embeddings: None,
        };
        assert!(data.metadata.is_none());
        assert!(data.embeddings.is_none());
    }

    #[test]
    fn test_search_result_tags() {
        let result = SearchResult {
            id: "mem-1".to_string(),
            score: 0.95,
            preview: "preview".to_string(),
            memory_type: "observation".to_string(),
            tags: vec!["tag1".to_string(), "tag2".to_string()],
            created: "2026-02-06".to_string(),
        };
        assert_eq!(result.tags.len(), 2);
        assert!(result.tags.contains(&"tag1".to_string()));
    }

    #[test]
    fn test_timeline_entry_metadata() {
        let entry = TimelineEntry {
            timestamp: 1708843200000,
            entry_type: "tool_use".to_string(),
            content: "executed tool".to_string(),
            metadata: Some(vec![MetadataEntry {
                key: "exit_code".to_string(),
                value: "0".to_string(),
            }]),
        };
        assert!(entry.metadata.is_some());
        let meta = entry.metadata.unwrap();
        assert_eq!(meta[0].key, "exit_code");
        assert_eq!(meta[0].value, "0");
    }

    #[test]
    fn test_memory_object_tags() {
        let mem = MemoryObject {
            id: "mem-1".to_string(),
            memory_type: "observation".to_string(),
            content: "content".to_string(),
            tags: vec!["important".to_string()],
            created: "2026-02-06".to_string(),
        };
        assert_eq!(mem.tags.len(), 1);
    }

    #[test]
    fn test_observation_object_embeddings() {
        let obs = ObservationObject {
            id: "obs-1".to_string(),
            timestamp: 1708843200000,
            session_id: "sess-1".to_string(),
            observation_type: "user_message".to_string(),
            content: "message".to_string(),
            metadata: vec![],
            has_embeddings: true,
        };
        assert!(obs.has_embeddings);
        assert_eq!(obs.metadata.len(), 0);
    }

    #[test]
    fn test_session_object_active() {
        let session = SessionObject {
            id: "sess-1".to_string(),
            project: "test_project".to_string(),
            user_prompt: "test prompt".to_string(),
            started_at: 1708843200000,
            ended_at: None,
            observation_count: 5,
        };
        assert!(session.ended_at.is_none());
        assert_eq!(session.observation_count, 5);
    }

    #[test]
    fn test_session_object_ended() {
        let session = SessionObject {
            id: "sess-2".to_string(),
            project: "test_project".to_string(),
            user_prompt: "test prompt".to_string(),
            started_at: 1708843200000,
            ended_at: Some(1708846800000),
            observation_count: 10,
        };
        assert!(session.ended_at.is_some());
        assert_eq!(session.ended_at.unwrap(), 1708846800000);
    }

    #[test]
    fn test_health_status_serialization() {
        let status = HealthStatus {
            is_healthy: true,
            uptime: 3600,
            active_sessions: 5,
            total_memories: 100,
        };

        let json = serde_json::to_string(&status).unwrap();
        assert!(json.contains("\"is_healthy\":true"));
        assert!(json.contains("\"uptime\":3600"));

        let deserialized: HealthStatus = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.is_healthy, status.is_healthy);
        assert_eq!(deserialized.uptime, status.uptime);
    }

    #[test]
    fn test_observation_data_serialization() {
        let data = ObservationData {
            observation_type: "tool_use".to_string(),
            content: "test content".to_string(),
            metadata: Some(vec![MetadataEntry {
                key: "tool".to_string(),
                value: "test_tool".to_string(),
            }]),
            embeddings: Some(vec![0.1, 0.2, 0.3]),
        };

        let json = serde_json::to_string(&data).unwrap();
        let deserialized: ObservationData = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.observation_type, data.observation_type);
        assert_eq!(deserialized.content, data.content);
        assert!(deserialized.metadata.is_some());
        assert!(deserialized.embeddings.is_some());
    }

    #[test]
    fn test_search_result_serialization() {
        let result = SearchResult {
            id: "mem-1".to_string(),
            score: 0.95,
            preview: "preview".to_string(),
            memory_type: "observation".to_string(),
            tags: vec!["tag1".to_string()],
            created: "2026-02-06".to_string(),
        };

        let json = serde_json::to_string(&result).unwrap();
        let deserialized: SearchResult = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.id, result.id);
        assert_eq!(deserialized.score, result.score);
        assert_eq!(deserialized.tags.len(), 1);
    }

    #[test]
    fn test_empty_tags() {
        let result = SearchResult {
            id: "mem-empty".to_string(),
            score: 1.0,
            preview: "preview".to_string(),
            memory_type: "observation".to_string(),
            tags: vec![],
            created: "2026-02-06".to_string(),
        };
        assert_eq!(result.tags.len(), 0);
    }

    #[test]
    fn test_long_content() {
        let long_content = "x".repeat(10000);
        let data = ObservationData {
            observation_type: "user_message".to_string(),
            content: long_content.clone(),
            metadata: None,
            embeddings: None,
        };
        assert_eq!(data.content.len(), 10000);
    }

    #[test]
    fn test_openai_embedding_dimension() {
        let embeddings: Vec<f64> = (0..1536).map(|i| i as f64 * 0.001).collect();
        let data = ObservationData {
            observation_type: "user_message".to_string(),
            content: "test".to_string(),
            metadata: None,
            embeddings: Some(embeddings),
        };
        assert!(data.embeddings.is_some());
        assert_eq!(data.embeddings.unwrap().len(), 1536);
    }

    #[test]
    fn test_many_metadata_entries() {
        let metadata: Vec<MetadataEntry> = (0..100)
            .map(|i| MetadataEntry {
                key: format!("key_{}", i),
                value: format!("value_{}", i),
            })
            .collect();

        let data = ObservationData {
            observation_type: "tool_use".to_string(),
            content: "test".to_string(),
            metadata: Some(metadata),
            embeddings: None,
        };

        assert!(data.metadata.is_some());
        assert_eq!(data.metadata.unwrap().len(), 100);
    }
}

