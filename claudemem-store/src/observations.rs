//! Observations Store
//!
//! Provides storage and retrieval for observations with:
//! - Session-scoped queries
//! - Type filtering
//! - Tag-based filtering
//! - Time-based queries
//! - Batch operations

use std::collections::{HashMap, HashSet};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use claudemem_core::Observation;

/// Observation query filter
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ObservationFilter {
    /// Filter by project
    pub project: Option<String>,
    /// Filter by type(s)
    #[serde(default)]
    pub types: Vec<String>,
    /// Filter by tag(s) - observation must have at least one
    #[serde(default)]
    pub tags: Vec<String>,
    /// Filter by metadata key-value pairs
    #[serde(default)]
    pub metadata: HashMap<String, String>,
    /// Content search query (partial match)
    pub content_query: Option<String>,
}

/// Observation query options
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct QueryOptions {
    /// Order by date descending
    pub order_desc: bool,
    /// Limit results
    pub limit: Option<usize>,
}

impl Default for QueryOptions {
    fn default() -> Self {
        Self {
            order_desc: true,
            limit: None,
        }
    }
}

/// Observation with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredObservation {
    /// The observation data
    pub observation: Observation,
    /// Database row ID (for compatibility)
    pub row_id: Option<i64>,
    /// Session ID
    pub session_id: String,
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

/// Observations store
pub struct ObservationsStore {
    // In the .cmem file format, observations are stored in the data segments
    // and indexed via Tantivy for full-text search
    // For now, we'll use an in-memory HashMap that would be replaced with
    // proper data segment storage in a production implementation
    observations: HashMap<String, StoredObservation>,
    by_session: HashMap<String, Vec<String>>,
    by_project: HashMap<String, Vec<String>>,
    by_type: HashMap<String, Vec<String>>,
}

impl ObservationsStore {
    /// Create a new observations store
    pub fn new() -> Self {
        Self {
            observations: HashMap::new(),
            by_session: HashMap::new(),
            by_project: HashMap::new(),
            by_type: HashMap::new(),
        }
    }

    /// Store an observation
    pub fn store(
        &mut self,
        observation: Observation,
        session_id: String,
        project: String,
        prompt_number: Option<i32>,
        discovery_tokens: i32,
    ) -> Result<String> {
        let id = observation.id.clone();
        let created_at = observation.timestamp.to_rfc3339();
        let created_at_epoch = observation.timestamp.timestamp_millis();
        let type_str = observation.observation_type.to_string();

        // Extract session ID from observation if not provided
        let session_id = if session_id.is_empty() {
            observation.session_id.clone()
        } else {
            session_id
        };

        let stored = StoredObservation {
            observation,
            row_id: None,
            session_id: session_id.clone(),
            project: project.clone(),
            prompt_number,
            discovery_tokens,
            created_at,
            created_at_epoch,
        };

        // Store by ID
        self.observations.insert(id.clone(), stored);

        // Index by session
        self.by_session
            .entry(session_id)
            .or_insert_with(Vec::new)
            .push(id.clone());

        // Index by project
        self.by_project
            .entry(project)
            .or_insert_with(Vec::new)
            .push(id.clone());

        // Index by type
        self.by_type
            .entry(type_str)
            .or_insert_with(Vec::new)
            .push(id.clone());

        Ok(id)
    }

    /// Get an observation by ID
    pub fn get(&self, id: &str) -> Option<&StoredObservation> {
        self.observations.get(id)
    }

    /// Get observations by session ID
    pub fn get_by_session(&self, session_id: &str) -> Vec<&StoredObservation> {
        self.by_session
            .get(session_id)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| self.observations.get(id))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Get observations by session ID with time ordering
    pub fn get_timeline_by_session(&self, session_id: &str) -> Vec<&StoredObservation> {
        let mut obs = self.get_by_session(session_id);
        obs.sort_by_key(|o| o.created_at_epoch);
        obs
    }

    /// Query observations with filters
    pub fn query(
        &self,
        filter: &ObservationFilter,
        options: &QueryOptions,
    ) -> Result<Vec<&StoredObservation>> {
        let mut results: Vec<&StoredObservation> = self
            .observations
            .values()
            .filter(|obs| self.matches_filter(obs, filter))
            .collect();

        // Sort by timestamp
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

    /// Get observations by type
    pub fn get_by_type(&self, obs_type: &str) -> Vec<&StoredObservation> {
        self.by_type
            .get(obs_type)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| self.observations.get(id))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Get recent observations for a project
    pub fn get_recent_for_project(
        &self,
        project: &str,
        limit: usize,
    ) -> Vec<&StoredObservation> {
        let mut obs: Vec<&StoredObservation> = self
            .by_project
            .get(project)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| self.observations.get(id))
                    .filter(|o| &o.project == project)
                    .collect()
            })
            .unwrap_or_default();

        obs.sort_by_key(|o| o.created_at_epoch);
        obs.reverse();
        obs.truncate(limit);
        obs
    }

    /// Get recent observations across all projects
    pub fn get_recent(&self, limit: usize) -> Vec<&StoredObservation> {
        let mut observations: Vec<&StoredObservation> = self.observations.values().collect();
        observations.sort_by_key(|o| o.created_at_epoch);
        observations.reverse();
        observations.truncate(limit);
        observations
    }

    /// Get all unique tags from observations
    pub fn get_all_tags(&self) -> HashSet<String> {
        let mut tags = HashSet::new();
        for obs in self.observations.values() {
            for tag in &obs.observation.tags {
                tags.insert(tag.clone());
            }
        }
        tags
    }

    /// Get all unique metadata keys from observations
    pub fn get_all_metadata_keys(&self) -> HashSet<String> {
        let mut keys = HashSet::new();
        for obs in self.observations.values() {
            for key in obs.observation.metadata.keys() {
                keys.insert(key.clone());
            }
        }
        keys
    }

    /// Check if observation matches filter
    fn matches_filter(&self, obs: &StoredObservation, filter: &ObservationFilter) -> bool {
        // Project filter
        if let Some(project) = &filter.project {
            if &obs.project != project {
                return false;
            }
        }

        // Type filter
        if !filter.types.is_empty() {
            let type_str = obs.observation.observation_type.to_string();
            if !filter.types.contains(&type_str) {
                return false;
            }
        }

        // Tag filter - must have at least one
        if !filter.tags.is_empty() {
            let has_tag = filter
                .tags
                .iter()
                .any(|t| obs.observation.tags.contains(t));
            if !has_tag {
                return false;
            }
        }

        // Metadata filter - all key-value pairs must match
        if !filter.metadata.is_empty() {
            for (key, value) in &filter.metadata {
                if obs.observation.metadata.get(key) != Some(value) {
                    return false;
                }
            }
        }

        // Content query filter
        if let Some(query) = &filter.content_query {
            let query_lower = query.to_lowercase();
            if !obs.observation.content.to_lowercase().contains(&query_lower) {
                return false;
            }
        }

        true
    }

    /// Count observations
    pub fn count(&self) -> usize {
        self.observations.len()
    }

    /// Count observations by session
    pub fn count_by_session(&self, session_id: &str) -> usize {
        self.by_session.get(session_id).map(|v| v.len()).unwrap_or(0)
    }

    /// Count observations by project
    pub fn count_by_project(&self, project: &str) -> usize {
        self.by_project
            .get(project)
            .map(|v| v.len())
            .unwrap_or(0)
    }

    /// Count observations by type
    pub fn count_by_type(&self, obs_type: &str) -> usize {
        self.by_type.get(obs_type).map(|v| v.len()).unwrap_or(0)
    }
}

impl Default for ObservationsStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use claudemem_core::ObservationType;

    #[test]
    fn test_store_and_get() {
        let mut store = ObservationsStore::new();

        let observation = Observation::new(
            "session_1".to_string(),
            ObservationType::ToolUse,
            "Test content".to_string(),
        );

        let id = store
            .store(
                observation,
                "".to_string(), // Use session_id from observation
                "project_1".to_string(),
                Some(1),
                100,
            )
            .unwrap();

        let retrieved = store.get(&id);
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().session_id, "session_1");
    }

    #[test]
    fn test_get_by_session() {
        let mut store = ObservationsStore::new();

        let obs1 = Observation::new(
            "session_1".to_string(),
            ObservationType::ToolUse,
            "Content 1".to_string(),
        );

        let obs2 = Observation::new(
            "session_2".to_string(),
            ObservationType::UserMessage,
            "Content 2".to_string(),
        );

        store
            .store(obs1, "".to_string(), "project_1".to_string(), None, 0)
            .unwrap();

        store
            .store(obs2, "".to_string(), "project_1".to_string(), None, 0)
            .unwrap();

        let session1_obs = store.get_by_session("session_1");
        assert_eq!(session1_obs.len(), 1);
        assert_eq!(session1_obs[0].session_id, "session_1");

        let session2_obs = store.get_by_session("session_2");
        assert_eq!(session2_obs.len(), 1);
    }

    #[test]
    fn test_query_by_type() {
        let mut store = ObservationsStore::new();

        let obs1 = Observation::new(
            "session_1".to_string(),
            ObservationType::ToolUse,
            "Content 1".to_string(),
        );

        let obs2 = Observation::new(
            "session_1".to_string(),
            ObservationType::UserMessage,
            "Content 2".to_string(),
        );

        store
            .store(obs1, "".to_string(), "project_1".to_string(), None, 0)
            .unwrap();

        store
            .store(obs2, "".to_string(), "project_1".to_string(), None, 0)
            .unwrap();

        let mut filter = ObservationFilter::default();
        filter.types.push("tool_use".to_string());

        let results = store.query(&filter, &QueryOptions::default()).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(
            results[0].observation.observation_type,
            ObservationType::ToolUse
        );
    }

    #[test]
    fn test_query_by_tag() {
        let mut store = ObservationsStore::new();

        let obs1 = Observation::new(
            "session_1".to_string(),
            ObservationType::ToolUse,
            "Content 1".to_string(),
        )
        .with_tag("rust")
        .with_tag("debugging");

        let obs2 = Observation::new(
            "session_1".to_string(),
            ObservationType::UserMessage,
            "Content 2".to_string(),
        )
        .with_tag("help");

        store
            .store(obs1, "".to_string(), "project_1".to_string(), None, 0)
            .unwrap();

        store
            .store(obs2, "".to_string(), "project_1".to_string(), None, 0)
            .unwrap();

        let mut filter = ObservationFilter::default();
        filter.tags.push("rust".to_string());

        let results = store.query(&filter, &QueryOptions::default()).unwrap();
        assert_eq!(results.len(), 1);
        assert!(results[0].observation.tags.contains(&"rust".to_string()));
    }

    #[test]
    fn test_query_by_content() {
        let mut store = ObservationsStore::new();

        let obs1 = Observation::new(
            "session_1".to_string(),
            ObservationType::ToolUse,
            "Read main.rs file".to_string(),
        );

        let obs2 = Observation::new(
            "session_1".to_string(),
            ObservationType::ToolUse,
            "Write test.txt".to_string(),
        );

        store
            .store(obs1, "".to_string(), "project_1".to_string(), None, 0)
            .unwrap();

        store
            .store(obs2, "".to_string(), "project_1".to_string(), None, 0)
            .unwrap();

        let mut filter = ObservationFilter::default();
        filter.content_query = Some("main.rs".to_string());

        let results = store.query(&filter, &QueryOptions::default()).unwrap();
        assert_eq!(results.len(), 1);
        assert!(results[0].observation.content.contains("main.rs"));
    }

    #[test]
    fn test_count() {
        let mut store = ObservationsStore::new();

        assert_eq!(store.count(), 0);

        let obs1 = Observation::new(
            "session_1".to_string(),
            ObservationType::ToolUse,
            "Content".to_string(),
        );

        store
            .store(obs1, "".to_string(), "project_1".to_string(), None, 0)
            .unwrap();

        assert_eq!(store.count(), 1);
        assert_eq!(store.count_by_session("session_1"), 1);
        assert_eq!(store.count_by_session("session_2"), 0);
        assert_eq!(store.count_by_project("project_1"), 1);
        assert_eq!(store.count_by_project("project_2"), 0);
    }
}
