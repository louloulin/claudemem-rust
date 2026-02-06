//! ClaudeMem Storage Layer
//!
//! Provides Memvid-inspired storage with:
//! - Header codec for metadata
//! - Write-Ahead Log (WAL) for durability
//! - Frame compression with zstd
//! - Tantivy integration for full-text search
//! - HNSW integration for vector search
//! - Migration system for schema evolution

pub mod header;
pub mod wal;
pub mod frame;
pub mod search;
pub mod store;
pub mod migration;
pub mod observations;
pub mod sessions;
pub mod summaries;
pub mod timeline;

pub use header::{FileHeader, HEADER_SIZE};
pub use wal::Wal;
pub use frame::Frame;
pub use search::{SearchEngine, SearchResult, SearchResultType};
pub use store::MemStore;
pub use migration::MigrationEngine;
pub use observations::{ObservationsStore, ObservationFilter, QueryOptions as ObsQueryOptions, StoredObservation};
pub use sessions::{SessionsStore, SessionFilter, SessionQueryOptions, StoredSession, SessionStatus};
pub use summaries::{SummariesStore, SummaryFilter, SummaryQueryOptions, StoredSummary};
pub use timeline::{Timeline, SessionStats};
