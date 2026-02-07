//! Summary data structure (RAG compressed blocks)

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Unique identifier for a summary
pub type SummaryId = String;

/// Summary - AI-compressed block of observations (RAG)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Summary {
    /// Unique identifier (format: `sum-{uuid}`)
    pub id: SummaryId,

    /// Session ID this summary belongs to
    pub session_id: String,

    /// Compressed content (AI-generated)
    pub content: String,

    /// Key points extracted from observations
    pub key_points: Vec<String>,

    /// Tags for categorization
    pub tags: Vec<String>,

    /// Creation timestamp
    pub created_at: DateTime<Utc>,

    /// IDs of observations included in this summary
    pub observation_ids: Vec<String>,
}

impl Summary {
    /// Create a new summary
    pub fn new(session_id: String, content: String, key_points: Vec<String>) -> Self {
        Self {
            id: Self::generate_id(),
            session_id,
            content,
            key_points,
            tags: Vec::new(),
            created_at: Utc::now(),
            observation_ids: Vec::new(),
        }
    }

    /// Generate a unique summary ID
    ///
    /// Format: `sum-{uuid}`
    pub fn generate_id() -> SummaryId {
        format!("sum-{}", Uuid::new_v4())
    }

    /// Add a tag to the summary
    pub fn with_tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }

    /// Add observation IDs to this summary
    pub fn with_observations(mut self, ids: Vec<String>) -> Self {
        self.observation_ids = ids;
        self
    }

    /// Returns true if this summary matches the given search query
    pub fn matches_query(&self, query: &str) -> bool {
        let query_lower = query.to_lowercase();
        self.content.to_lowercase().contains(&query_lower)
            || self
                .key_points
                .iter()
                .any(|kp| kp.to_lowercase().contains(&query_lower))
            || self
                .tags
                .iter()
                .any(|tag| tag.to_lowercase().contains(&query_lower))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_summary_creation() {
        let summary = Summary::new(
            "session-123".to_string(),
            "User worked on authentication".to_string(),
            vec![
                "Added login form".to_string(),
                "Fixed token handling".to_string(),
            ],
        );

        assert!(summary.id.starts_with("sum-"));
        assert_eq!(summary.content, "User worked on authentication");
        assert_eq!(summary.key_points.len(), 2);
    }

    #[test]
    fn test_summary_with_tags() {
        let summary = Summary::new(
            "session-123".to_string(),
            "Debugged network issue".to_string(),
            vec![],
        )
        .with_tag("debugging")
        .with_tag("network");

        assert_eq!(summary.tags.len(), 2);
    }

    #[test]
    fn test_summary_matches_query() {
        let summary = Summary {
            id: "sum-123".to_string(),
            session_id: "session-456".to_string(),
            content: "Implemented feature X".to_string(),
            key_points: vec!["Added API endpoint".to_string()],
            tags: vec!["feature".to_string()],
            created_at: Utc::now(),
            observation_ids: vec![],
        };

        assert!(summary.matches_query("API"));
        assert!(summary.matches_query("endpoint"));
        assert!(summary.matches_query("feature"));
        assert!(!summary.matches_query("bug"));
    }
}
