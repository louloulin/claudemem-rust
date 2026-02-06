//! Storage trait abstractions for Claude-Mem
//!
//! This module defines the core storage traits that allow multiple storage backends.
//! All traits are async to support both synchronous (in-memory) and asynchronous
//! (file, database) storage implementations.

use crate::{Observation, Session, Summary};
use crate::storage::error::StorageResult;
use chrono::{DateTime, Utc};

/// Result type from search operations
#[derive(Debug, Clone)]
pub struct SearchResult {
    /// Item ID
    pub id: String,
    /// Relevance score (0.0 to 1.0)
    pub score: f32,
    /// Result type
    pub result_type: SearchResultType,
}

/// Type of search result
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchResultType {
    /// Observation result
    Observation,
    /// Summary result
    Summary,
    /// Session result
    Session,
}

/// Observation storage trait
///
/// Provides CRUD operations for observations.
#[async_trait::async_trait]
pub trait ObservationStore: Send + Sync {
    /// Store an observation
    async fn store_observation(&mut self, observation: Observation) -> StorageResult<()>;

    /// Get an observation by ID
    async fn get_observation(&self, id: &str) -> StorageResult<Option<Observation>>;

    /// List all observations for a session
    async fn list_observations_by_session(&self, session_id: &str) -> StorageResult<Vec<Observation>>;

    /// Delete an observation by ID
    async fn delete_observation(&mut self, id: &str) -> StorageResult<()>;

    /// Count observations for a session
    async fn count_observations(&self, session_id: &str) -> StorageResult<usize>;
}

/// Session storage trait
///
/// Provides CRUD operations for sessions.
#[async_trait::async_trait]
pub trait SessionStore: Send + Sync {
    /// Store a new session
    async fn store_session(&mut self, session: Session) -> StorageResult<()>;

    /// Get a session by ID
    async fn get_session(&self, id: &str) -> StorageResult<Option<Session>>;

    /// Update an existing session
    async fn update_session(&mut self, session: Session) -> StorageResult<()>;

    /// List all sessions for a project
    async fn list_sessions_by_project(&self, project: &str) -> StorageResult<Vec<Session>>;

    /// List all active sessions
    async fn list_active_sessions(&self) -> StorageResult<Vec<Session>>;

    /// Delete a session by ID
    async fn delete_session(&mut self, id: &str) -> StorageResult<()>;

    /// Get the most recent session for a project
    async fn get_latest_session(&self, project: &str) -> StorageResult<Option<Session>>;
}

/// Summary storage trait
///
/// Provides CRUD operations for summaries.
#[async_trait::async_trait]
pub trait SummaryStore: Send + Sync {
    /// Store a new summary
    async fn store_summary(&mut self, summary: Summary) -> StorageResult<()>;

    /// Get a summary by ID
    async fn get_summary(&self, id: &str) -> StorageResult<Option<Summary>>;

    /// List all summaries for a session
    async fn list_summaries_by_session(&self, session_id: &str) -> StorageResult<Vec<Summary>>;

    /// Delete a summary by ID
    async fn delete_summary(&mut self, id: &str) -> StorageResult<()>;

    /// Get the latest summary for a session
    async fn get_latest_summary(&self, session_id: &str) -> StorageResult<Option<Summary>>;
}

/// Timeline query trait
///
/// Provides time-based queries for observations.
#[async_trait::async_trait]
pub trait TimelineQuery: Send + Sync {
    /// Get all observations for a session in chronological order
    async fn get_timeline(&self, session_id: &str) -> StorageResult<Vec<Observation>>;

    /// Get observations for a session within a time range
    async fn get_timeline_range(
        &self,
        session_id: &str,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> StorageResult<Vec<Observation>>;

    /// Get recent observations (across all sessions)
    async fn get_recent_observations(&self, limit: usize) -> StorageResult<Vec<Observation>>;

    /// Get observations for a session after a specific timestamp
    async fn get_observations_after(
        &self,
        session_id: &str,
        timestamp: DateTime<Utc>,
    ) -> StorageResult<Vec<Observation>>;
}

/// Search backend trait
///
/// Provides search capabilities across stored data.
#[async_trait::async_trait]
pub trait SearchBackend: Send + Sync {
    /// Full-text search
    ///
    /// Returns search results sorted by relevance score.
    async fn search_text(
        &self,
        query: &str,
        limit: usize,
    ) -> StorageResult<Vec<SearchResult>>;

    /// Vector similarity search
    ///
    /// Returns results sorted by cosine similarity.
    async fn search_vector(
        &self,
        embedding: &[f32],
        limit: usize,
    ) -> StorageResult<Vec<SearchResult>>;

    /// Hybrid search combining text and vector search
    ///
    /// Uses Reciprocal Rank Fusion (RRF) to combine results.
    /// Alpha parameter (0.0 to 1.0) controls weighting:
    /// - 0.0: Full-text search only
    /// - 0.5: Equal weight
    /// - 1.0: Vector search only
    async fn search_hybrid(
        &self,
        text_query: Option<&str>,
        embedding: Option<&[f32]>,
        limit: usize,
        alpha: f32,
    ) -> StorageResult<Vec<SearchResult>>;
}

/// Combined storage trait
///
/// Provides all storage operations in a single trait for convenience.
#[async_trait::async_trait]
pub trait Storage:
    ObservationStore + SessionStore + SummaryStore + TimelineQuery + SearchBackend
{
}

/// Blanket implementation for any type that implements all required traits
impl<T> Storage for T where
    T: ObservationStore + SessionStore + SummaryStore + TimelineQuery + SearchBackend
{
}
