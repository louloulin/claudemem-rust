//! Summaries Store
//!
//! Provides storage and retrieval for session summaries with:
//! - Session-scoped queries
//! - Project filtering
//! - Tag-based filtering
//! - Time-based queries
//! - Observation linking

use std::collections::{HashMap, HashSet};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use claudemem_core::Summary;

/// Summary query filter
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SummaryFilter {
    /// Filter by project
    pub project: Option<String>,
    /// Filter by session ID
    pub session_id: Option<String>,
    /// Filter by tag(s) - summary must have at least one
    #[serde(default)]
    pub tags: Vec<String>,
    /// Content search query (partial match)
    pub content_query: Option<String>,
    /// Minimum creation time (epoch milliseconds)
    pub min_created_epoch: Option<i64>,
    /// Maximum creation time (epoch milliseconds)
    pub max_created_epoch: Option<i64>,
}

/// Summary query options
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct SummaryQueryOptions {
    /// Order by creation time descending
    pub order_desc: bool,
    /// Limit results
    pub limit: Option<usize>,
}

impl Default for SummaryQueryOptions {
    fn default() -> Self {
        Self {
            order_desc: true,
            limit: None,
        }
    }
}

/// Summary with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredSummary {
    /// The summary data
    pub summary: Summary,
    /// Database row ID (for compatibility)
    pub row_id: Option<i64>,
    /// Project name
    pub project: String,
    /// Prompt number (if associated with a prompt)
    pub prompt_number: Option<i32>,
    /// Discovery tokens
    pub discovery_tokens: i32,
    /// Creation timestamp (ISO string)
    pub created_at: String,
    /// Creation timestamp (epoch milliseconds)
    pub created_at_epoch: i64,
}

/// Summaries store
pub struct SummariesStore {
    // In the .cmem file format, summaries are stored in the data segments
    // For now, we'll use an in-memory HashMap
    summaries: HashMap<String, StoredSummary>,
    by_session: HashMap<String, Vec<String>>,
    by_project: HashMap<String, Vec<String>>,
}

impl SummariesStore {
    /// Create a new summaries store
    pub fn new() -> Self {
        Self {
            summaries: HashMap::new(),
            by_session: HashMap::new(),
            by_project: HashMap::new(),
        }
    }

    /// Store a summary
    pub fn store(
        &mut self,
        summary: Summary,
        project: String,
        prompt_number: Option<i32>,
        discovery_tokens: i32,
    ) -> Result<String> {
        let id = summary.id.clone();
        let session_id = summary.session_id.clone();
        let created_at = summary.created_at.to_rfc3339();
        let created_at_epoch = summary.created_at.timestamp_millis();
        let project_clone = project.clone();

        let stored = StoredSummary {
            summary,
            row_id: None,
            project,
            prompt_number,
            discovery_tokens,
            created_at,
            created_at_epoch,
        };

        // Store by ID
        self.summaries.insert(id.clone(), stored);

        // Index by session
        self.by_session
            .entry(session_id)
            .or_insert_with(Vec::new)
            .push(id.clone());

        // Index by project
        self.by_project
            .entry(project_clone)
            .or_insert_with(Vec::new)
            .push(id.clone());

        Ok(id)
    }

    /// Get a summary by ID
    pub fn get(&self, id: &str) -> Option<&StoredSummary> {
        self.summaries.get(id)
    }

    /// Get summaries by session ID
    pub fn get_by_session(&self, session_id: &str) -> Vec<&StoredSummary> {
        self.by_session
            .get(session_id)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| self.summaries.get(id))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Get most recent summary for a session
    pub fn get_latest_for_session(&self, session_id: &str) -> Option<&StoredSummary> {
        let mut summaries = self.get_by_session(session_id);
        if summaries.is_empty() {
            return None;
        }
        summaries.sort_by_key(|s| s.created_at_epoch);
        summaries.reverse();
        summaries.first().copied()
    }

    /// Query summaries with filters
    pub fn query(
        &self,
        filter: &SummaryFilter,
        options: &SummaryQueryOptions,
    ) -> Result<Vec<&StoredSummary>> {
        let mut results: Vec<&StoredSummary> = self
            .summaries
            .values()
            .filter(|s| self.matches_filter(s, filter))
            .collect();

        // Sort by creation time
        if options.order_desc {
            results.sort_by(|a, b| b.created_at_epoch.cmp(&a.created_at_epoch));
        } else {
            results.sort_by(|a, b| a.created_at_epoch.cmp(&b.created_at_epoch));
        }

        // Apply limit
        if let Some(limit) = options.limit {
            results.truncate(limit);
        }

        Ok(results)
    }

    /// Get recent summaries for a project
    pub fn get_recent_for_project(
        &self,
        project: &str,
        limit: usize,
    ) -> Vec<&StoredSummary> {
        let mut summaries: Vec<&StoredSummary> = self
            .by_project
            .get(project)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| self.summaries.get(id))
                    .filter(|s| &s.project == project)
                    .collect()
            })
            .unwrap_or_default();

        summaries.sort_by_key(|s| s.created_at_epoch);
        summaries.reverse();
        summaries.truncate(limit);
        summaries
    }

    /// Get recent summaries across all projects
    pub fn get_recent(&self, limit: usize) -> Vec<&StoredSummary> {
        let mut summaries: Vec<&StoredSummary> = self.summaries.values().collect();
        summaries.sort_by_key(|s| s.created_at_epoch);
        summaries.reverse();
        summaries.truncate(limit);
        summaries
    }

    /// Get all unique tags from summaries
    pub fn get_all_tags(&self) -> HashSet<String> {
        let mut tags = HashSet::new();
        for summary in self.summaries.values() {
            for tag in &summary.summary.tags {
                tags.insert(tag.clone());
            }
        }
        tags
    }

    /// Check if summary matches filter
    fn matches_filter(&self, summary: &StoredSummary, filter: &SummaryFilter) -> bool {
        // Project filter
        if let Some(project) = &filter.project {
            if &summary.project != project {
                return false;
            }
        }

        // Session ID filter
        if let Some(session_id) = &filter.session_id {
            if &summary.summary.session_id != session_id {
                return false;
            }
        }

        // Tag filter - must have at least one
        if !filter.tags.is_empty() {
            let has_tag = filter
                .tags
                .iter()
                .any(|t| summary.summary.tags.contains(t));
            if !has_tag {
                return false;
            }
        }

        // Content query filter
        if let Some(query) = &filter.content_query {
            let query_lower = query.to_lowercase();
            let content_matches = summary.summary.content.to_lowercase().contains(&query_lower);
            let key_points_match = summary
                .summary
                .key_points
                .iter()
                .any(|kp| kp.to_lowercase().contains(&query_lower));

            if !content_matches && !key_points_match {
                return false;
            }
        }

        // Creation time range
        if let Some(min) = filter.min_created_epoch {
            if summary.created_at_epoch < min {
                return false;
            }
        }

        if let Some(max) = filter.max_created_epoch {
            if summary.created_at_epoch > max {
                return false;
            }
        }

        true
    }

    /// Count summaries
    pub fn count(&self) -> usize {
        self.summaries.len()
    }

    /// Count summaries by session
    pub fn count_by_session(&self, session_id: &str) -> usize {
        self.by_session.get(session_id).map(|v| v.len()).unwrap_or(0)
    }

    /// Count summaries by project
    pub fn count_by_project(&self, project: &str) -> usize {
        self.by_project
            .get(project)
            .map(|v| v.len())
            .unwrap_or(0)
    }
}

impl Default for SummariesStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_store_and_get() {
        let mut store = SummariesStore::new();

        let summary = Summary::new(
            "session_1".to_string(),
            "Test content".to_string(),
            vec!["Key point 1".to_string(), "Key point 2".to_string()],
        );

        let id = store
            .store(summary, "project_1".to_string(), Some(1), 100)
            .unwrap();

        let retrieved = store.get(&id);
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().project, "project_1");
    }

    #[test]
    fn test_get_by_session() {
        let mut store = SummariesStore::new();

        let summary1 = Summary::new(
            "session_1".to_string(),
            "Content 1".to_string(),
            vec![],
        );

        let summary2 = Summary::new(
            "session_2".to_string(),
            "Content 2".to_string(),
            vec![],
        );

        store
            .store(summary1, "project_1".to_string(), None, 0)
            .unwrap();

        store
            .store(summary2, "project_1".to_string(), None, 0)
            .unwrap();

        let session1_summaries = store.get_by_session("session_1");
        assert_eq!(session1_summaries.len(), 1);
        assert_eq!(session1_summaries[0].summary.session_id, "session_1");

        let session2_summaries = store.get_by_session("session_2");
        assert_eq!(session2_summaries.len(), 1);
    }

    #[test]
    fn test_get_latest_for_session() {
        let mut store = SummariesStore::new();

        let summary1 = Summary::new(
            "session_1".to_string(),
            "First summary".to_string(),
            vec![],
        );

        store
            .store(summary1, "project_1".to_string(), Some(1), 0)
            .unwrap();

        // Small delay to ensure different timestamps
        std::thread::sleep(std::time::Duration::from_millis(10));

        let summary2 = Summary::new(
            "session_1".to_string(),
            "Second summary".to_string(),
            vec![],
        );

        store
            .store(summary2, "project_1".to_string(), Some(2), 0)
            .unwrap();

        let latest = store.get_latest_for_session("session_1");
        assert!(latest.is_some());
        assert_eq!(latest.unwrap().summary.content, "Second summary");
    }

    #[test]
    fn test_query_by_tag() {
        let mut store = SummariesStore::new();

        let summary1 = Summary::new(
            "session_1".to_string(),
            "Content 1".to_string(),
            vec![],
        )
        .with_tag("rust")
        .with_tag("feature");

        let summary2 = Summary::new(
            "session_1".to_string(),
            "Content 2".to_string(),
            vec![],
        )
        .with_tag("bugfix");

        store
            .store(summary1, "project_1".to_string(), None, 0)
            .unwrap();

        store
            .store(summary2, "project_1".to_string(), None, 0)
            .unwrap();

        let mut filter = SummaryFilter::default();
        filter.tags.push("rust".to_string());

        let results = store.query(&filter, &SummaryQueryOptions::default()).unwrap();
        assert_eq!(results.len(), 1);
        assert!(results[0].summary.tags.contains(&"rust".to_string()));
    }

    #[test]
    fn test_query_by_content() {
        let mut store = SummariesStore::new();

        let summary1 = Summary::new(
            "session_1".to_string(),
            "Implemented authentication system".to_string(),
            vec![],
        );

        let summary2 = Summary::new(
            "session_1".to_string(),
            "Fixed bug in database".to_string(),
            vec![],
        );

        store
            .store(summary1, "project_1".to_string(), None, 0)
            .unwrap();

        store
            .store(summary2, "project_1".to_string(), None, 0)
            .unwrap();

        let mut filter = SummaryFilter::default();
        filter.content_query = Some("authentication".to_string());

        let results = store.query(&filter, &SummaryQueryOptions::default()).unwrap();
        assert_eq!(results.len(), 1);
        assert!(results[0].summary.content.contains("authentication"));
    }

    #[test]
    fn test_count() {
        let mut store = SummariesStore::new();

        assert_eq!(store.count(), 0);

        let summary1 = Summary::new(
            "session_1".to_string(),
            "Content".to_string(),
            vec![],
        );

        store
            .store(summary1, "project_1".to_string(), None, 0)
            .unwrap();

        assert_eq!(store.count(), 1);
        assert_eq!(store.count_by_session("session_1"), 1);
        assert_eq!(store.count_by_session("session_2"), 0);
        assert_eq!(store.count_by_project("project_1"), 1);
        assert_eq!(store.count_by_project("project_2"), 0);
    }
}
