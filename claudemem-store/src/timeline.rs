//! Timeline query implementation
//!
//! Provides time-based queries for observations and sessions with pagination support.

use crate::observations::ObservationsStore;
use crate::sessions::SessionsStore;
use chrono::{DateTime, Utc};
use claudemem_core::storage::StorageError;
use claudemem_core::Observation;

/// Timeline query engine
///
/// Combines observations and sessions to provide chronological timeline views
/// with pagination support.
pub struct Timeline<'a> {
    /// Observations storage backend
    observations: &'a ObservationsStore,
    /// Sessions storage backend
    _sessions: &'a SessionsStore,
}

impl<'a> Timeline<'a> {
    /// Create a new timeline query engine
    pub fn new(observations: &'a ObservationsStore, sessions: &'a SessionsStore) -> Self {
        Self {
            observations,
            _sessions: sessions,
        }
    }

    /// Get observations for a session in chronological order
    ///
    /// # Arguments
    /// * `session_id` - The memory session ID to query
    /// * `limit` - Optional maximum number of observations to return
    ///
    /// # Returns
    /// Observations sorted by timestamp (oldest first)
    pub fn get_session_observations(
        &self,
        session_id: &str,
        limit: Option<usize>,
    ) -> Result<Vec<Observation>, StorageError> {
        let mut obs = self.observations.get_timeline_by_session(session_id);

        // Apply limit if specified
        if let Some(n) = limit {
            obs.truncate(n);
        }

        // Convert StoredObservation to Observation
        let result = obs.into_iter().map(|o| o.observation.clone()).collect();
        Ok(result)
    }

    /// Get observations within a time range for a session
    ///
    /// # Arguments
    /// * `session_id` - The memory session ID to query
    /// * `start` - Start of time range (inclusive)
    /// * `end` - End of time range (inclusive)
    /// * `limit` - Optional maximum number of observations to return
    ///
    /// # Returns
    /// Observations within the time range, sorted by timestamp
    pub fn get_session_observations_range(
        &self,
        session_id: &str,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
        limit: Option<usize>,
    ) -> Result<Vec<Observation>, StorageError> {
        let mut obs = self.observations.get_timeline_by_session(session_id);

        // Filter by time range
        obs.retain(|o| {
            let timestamp = o.observation.timestamp;
            timestamp >= start && timestamp <= end
        });

        // Apply limit if specified
        if let Some(n) = limit {
            obs.truncate(n);
        }

        // Convert StoredObservation to Observation
        let result = obs.into_iter().map(|o| o.observation.clone()).collect();
        Ok(result)
    }

    /// Get recent observations across all sessions
    ///
    /// # Arguments
    /// * `limit` - Maximum number of observations to return
    /// * `offset` - Number of observations to skip (for pagination)
    ///
    /// # Returns
    /// Most recent observations from all sessions
    pub fn get_recent_observations(
        &self,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<Observation>, StorageError> {
        let mut obs = self.observations.get_recent(limit + offset);

        // Skip offset
        if offset > 0 && obs.len() > offset {
            obs = obs.into_iter().skip(offset).collect();
        } else if offset > 0 {
            obs = vec![];
        }

        // Convert StoredObservation to Observation
        let result = obs.into_iter().map(|o| o.observation.clone()).collect();
        Ok(result)
    }

    /// Get observations within a time range across all sessions
    ///
    /// # Arguments
    /// * `start` - Start of time range (inclusive)
    /// * `end` - End of time range (inclusive)
    /// * `limit` - Optional maximum number of observations to return
    /// * `offset` - Optional number of observations to skip
    ///
    /// # Returns
    /// Observations within the time range from any session
    pub fn get_observations_range(
        &self,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> Result<Vec<Observation>, StorageError> {
        // Get recent observations and filter by time range
        let fetch_limit = limit.unwrap_or(1000) + offset.unwrap_or(0);
        let mut obs = self.observations.get_recent(fetch_limit);

        // Filter by time range
        obs.retain(|o| {
            let timestamp = o.observation.timestamp;
            timestamp >= start && timestamp <= end
        });

        // Apply offset
        if let Some(n) = offset {
            if n > 0 && obs.len() > n {
                obs = obs.into_iter().skip(n).collect();
            } else if n > 0 {
                obs = vec![];
            }
        }

        // Apply limit
        if let Some(n) = limit {
            obs.truncate(n);
        }

        // Convert StoredObservation to Observation
        let result = obs.into_iter().map(|o| o.observation.clone()).collect();
        Ok(result)
    }

    /// Get timeline statistics for a session
    ///
    /// # Arguments
    /// * `session_id` - The memory session ID
    ///
    /// # Returns
    /// Statistics including total observation count and time range
    pub fn get_session_stats(&self, session_id: &str) -> Result<SessionStats, StorageError> {
        let count = self.observations.count_by_session(session_id);

        // Get all observations to find time range
        let observations = self.get_session_observations(session_id, None)?;

        let (start, end) = if observations.is_empty() {
            (None, None)
        } else {
            let first = &observations[0];
            let last = &observations[observations.len() - 1];
            (Some(first.timestamp), Some(last.timestamp))
        };

        Ok(SessionStats {
            observation_count: count,
            start_time: start,
            end_time: end,
        })
    }
}

/// Timeline statistics for a session
#[derive(Debug, Clone)]
pub struct SessionStats {
    /// Total number of observations in the session
    pub observation_count: usize,
    /// Earliest observation timestamp
    pub start_time: Option<DateTime<Utc>>,
    /// Latest observation timestamp
    pub end_time: Option<DateTime<Utc>>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::observations::ObservationsStore;
    use crate::sessions::SessionsStore;
    use claudemem_core::{Observation, ObservationType};
    use std::collections::HashMap;

    fn create_test_observation(
        id: &str,
        session_id: &str,
        timestamp: DateTime<Utc>,
    ) -> Observation {
        Observation {
            id: id.to_string(),
            timestamp,
            session_id: session_id.to_string(),
            observation_type: ObservationType::ToolUse,
            content: format!("Content for {}", id),
            embeddings: None,
            tags: vec![],
            metadata: HashMap::new(),
        }
    }

    #[test]
    fn test_get_session_observations() {
        let mut observations = ObservationsStore::new();
        let mut sessions = SessionsStore::new();

        // Create test session
        let session_id = "test-session-1";
        sessions
            .create_or_get(
                session_id.to_string(),
                "test-project".to_string(),
                "test-prompt".to_string(),
            )
            .unwrap();

        // Add observations
        let now = Utc::now();
        let obs1 =
            create_test_observation("obs-1", session_id, now - chrono::Duration::seconds(30));
        let obs2 =
            create_test_observation("obs-2", session_id, now - chrono::Duration::seconds(20));
        let obs3 =
            create_test_observation("obs-3", session_id, now - chrono::Duration::seconds(10));

        observations
            .store(
                obs1,
                session_id.to_string(),
                "test-project".to_string(),
                None,
                0,
            )
            .unwrap();
        observations
            .store(
                obs2,
                session_id.to_string(),
                "test-project".to_string(),
                None,
                0,
            )
            .unwrap();
        observations
            .store(
                obs3,
                session_id.to_string(),
                "test-project".to_string(),
                None,
                0,
            )
            .unwrap();

        let timeline = Timeline::new(&observations, &sessions);

        // Get all observations
        let result = timeline.get_session_observations(session_id, None).unwrap();
        assert_eq!(result.len(), 3);
        assert_eq!(result[0].id.to_string(), "obs-1");
        assert_eq!(result[1].id.to_string(), "obs-2");
        assert_eq!(result[2].id.to_string(), "obs-3");
    }

    #[test]
    fn test_get_session_observations_with_limit() {
        let mut observations = ObservationsStore::new();
        let mut sessions = SessionsStore::new();

        // Create test session
        let session_id = "test-session-2";
        sessions
            .create_or_get(
                session_id.to_string(),
                "test-project".to_string(),
                "test-prompt".to_string(),
            )
            .unwrap();

        // Add observations
        let now = Utc::now();
        for i in 1..=5 {
            let obs = create_test_observation(
                &format!("obs-{}", i),
                session_id,
                now - chrono::Duration::seconds(60 - i * 10),
            );
            observations
                .store(
                    obs,
                    session_id.to_string(),
                    "test-project".to_string(),
                    None,
                    0,
                )
                .unwrap();
        }

        let timeline = Timeline::new(&observations, &sessions);

        // Get with limit
        let result = timeline
            .get_session_observations(session_id, Some(3))
            .unwrap();
        assert_eq!(result.len(), 3);
    }

    #[test]
    fn test_get_session_observations_range() {
        let mut observations = ObservationsStore::new();
        let mut sessions = SessionsStore::new();

        // Create test session
        let session_id = "test-session-3";
        sessions
            .create_or_get(
                session_id.to_string(),
                "test-project".to_string(),
                "test-prompt".to_string(),
            )
            .unwrap();

        // Add observations at different times
        let now = Utc::now();
        let obs1 =
            create_test_observation("obs-1", session_id, now - chrono::Duration::seconds(30));
        let obs2 =
            create_test_observation("obs-2", session_id, now - chrono::Duration::seconds(20));
        let obs3 =
            create_test_observation("obs-3", session_id, now - chrono::Duration::seconds(10));

        observations
            .store(
                obs1,
                session_id.to_string(),
                "test-project".to_string(),
                None,
                0,
            )
            .unwrap();
        observations
            .store(
                obs2,
                session_id.to_string(),
                "test-project".to_string(),
                None,
                0,
            )
            .unwrap();
        observations
            .store(
                obs3,
                session_id.to_string(),
                "test-project".to_string(),
                None,
                0,
            )
            .unwrap();

        let timeline = Timeline::new(&observations, &sessions);

        // Query time range (should get obs2 and obs3)
        let start = now - chrono::Duration::seconds(25);
        let end = now - chrono::Duration::seconds(5);
        let result = timeline
            .get_session_observations_range(session_id, start, end, None)
            .unwrap();

        assert_eq!(result.len(), 2);
        assert_eq!(result[0].id.to_string(), "obs-2");
        assert_eq!(result[1].id.to_string(), "obs-3");
    }

    #[test]
    fn test_get_recent_observations() {
        let mut observations = ObservationsStore::new();
        let mut sessions = SessionsStore::new();

        // Create multiple sessions
        let session1 = "test-session-4a";
        let session2 = "test-session-4b";
        sessions
            .create_or_get(
                session1.to_string(),
                "test-project".to_string(),
                "test-prompt".to_string(),
            )
            .unwrap();
        sessions
            .create_or_get(
                session2.to_string(),
                "test-project".to_string(),
                "test-prompt".to_string(),
            )
            .unwrap();

        // Add observations to different sessions
        let now = Utc::now();
        let obs1 = create_test_observation("obs-1", session1, now - chrono::Duration::seconds(30));
        let obs2 = create_test_observation("obs-2", session2, now - chrono::Duration::seconds(20));
        let obs3 = create_test_observation("obs-3", session1, now - chrono::Duration::seconds(10));

        observations
            .store(
                obs1,
                session1.to_string(),
                "test-project".to_string(),
                None,
                0,
            )
            .unwrap();
        observations
            .store(
                obs2,
                session2.to_string(),
                "test-project".to_string(),
                None,
                0,
            )
            .unwrap();
        observations
            .store(
                obs3,
                session1.to_string(),
                "test-project".to_string(),
                None,
                0,
            )
            .unwrap();

        let timeline = Timeline::new(&observations, &sessions);

        // Get recent observations
        let result = timeline.get_recent_observations(2, 0).unwrap();
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn test_get_observations_range() {
        let mut observations = ObservationsStore::new();
        let mut sessions = SessionsStore::new();

        // Create test session
        let session_id = "test-session-5";
        sessions
            .create_or_get(
                session_id.to_string(),
                "test-project".to_string(),
                "test-prompt".to_string(),
            )
            .unwrap();

        // Add observations at different times
        let now = Utc::now();
        for i in 1..=5 {
            let obs = create_test_observation(
                &format!("obs-{}", i),
                session_id,
                now - chrono::Duration::seconds(60 - i * 10),
            );
            observations
                .store(
                    obs,
                    session_id.to_string(),
                    "test-project".to_string(),
                    None,
                    0,
                )
                .unwrap();
        }

        let timeline = Timeline::new(&observations, &sessions);

        // Query time range
        let start = now - chrono::Duration::seconds(55);
        let end = now - chrono::Duration::seconds(25);
        let result = timeline
            .get_observations_range(start, end, Some(3), Some(0))
            .unwrap();

        assert!(result.len() <= 3);
    }

    #[test]
    fn test_get_session_stats() {
        let mut observations = ObservationsStore::new();
        let mut sessions = SessionsStore::new();

        // Create test session
        let session_id = "test-session-6";
        sessions
            .create_or_get(
                session_id.to_string(),
                "test-project".to_string(),
                "test-prompt".to_string(),
            )
            .unwrap();

        // Add observations
        let now = Utc::now();
        let obs1 =
            create_test_observation("obs-1", session_id, now - chrono::Duration::seconds(30));
        let obs2 =
            create_test_observation("obs-2", session_id, now - chrono::Duration::seconds(20));

        observations
            .store(
                obs1,
                session_id.to_string(),
                "test-project".to_string(),
                None,
                0,
            )
            .unwrap();
        observations
            .store(
                obs2,
                session_id.to_string(),
                "test-project".to_string(),
                None,
                0,
            )
            .unwrap();

        let timeline = Timeline::new(&observations, &sessions);

        // Get stats
        let stats = timeline.get_session_stats(session_id).unwrap();
        assert_eq!(stats.observation_count, 2);
        assert!(stats.start_time.is_some());
        assert!(stats.end_time.is_some());
        assert!(stats.start_time < stats.end_time);
    }

    #[test]
    fn test_empty_session_timeline() {
        let observations = ObservationsStore::new();
        let mut sessions = SessionsStore::new();

        // Create empty session
        let session_id = "test-session-7";
        sessions
            .create_or_get(
                session_id.to_string(),
                "test-project".to_string(),
                "test-prompt".to_string(),
            )
            .unwrap();

        let timeline = Timeline::new(&observations, &sessions);

        // Get observations (should be empty)
        let result = timeline.get_session_observations(session_id, None).unwrap();
        assert_eq!(result.len(), 0);

        // Get stats
        let stats = timeline.get_session_stats(session_id).unwrap();
        assert_eq!(stats.observation_count, 0);
        assert!(stats.start_time.is_none());
        assert!(stats.end_time.is_none());
    }

    #[test]
    fn test_pagination_with_offset() {
        let mut observations = ObservationsStore::new();
        let mut sessions = SessionsStore::new();

        // Create test session
        let session_id = "test-session-8";
        sessions
            .create_or_get(
                session_id.to_string(),
                "test-project".to_string(),
                "test-prompt".to_string(),
            )
            .unwrap();

        // Add observations
        let now = Utc::now();
        for i in 1..=10 {
            let obs = create_test_observation(
                &format!("obs-{}", i),
                session_id,
                now - chrono::Duration::seconds(100 - i * 10),
            );
            observations
                .store(
                    obs,
                    session_id.to_string(),
                    "test-project".to_string(),
                    None,
                    0,
                )
                .unwrap();
        }

        let timeline = Timeline::new(&observations, &sessions);

        // Get first page
        let page1 = timeline.get_recent_observations(5, 0).unwrap();
        assert_eq!(page1.len(), 5);

        // Get second page
        let page2 = timeline.get_recent_observations(5, 5).unwrap();
        assert_eq!(page2.len(), 5);

        // Verify different content
        let ids1: Vec<String> = page1.iter().map(|o| o.id.to_string()).collect();
        let ids2: Vec<String> = page2.iter().map(|o| o.id.to_string()).collect();
        assert!(ids1 != ids2);
    }
}
