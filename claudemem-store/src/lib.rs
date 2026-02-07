//! ClaudeMem Storage Layer
//!
//! Provides Memvid-inspired storage with:
//! - Header codec for metadata
//! - Write-Ahead Log (WAL) for durability
//! - Frame compression with zstd
//! - Tantivy integration for full-text search
//! - HNSW integration for vector search
//! - Migration system for schema evolution

pub mod frame;
pub mod header;
pub mod migration;
pub mod observations;
pub mod sdk_integration;
pub mod search;
pub mod session_manager;
pub mod session_recovery;
pub mod sessions;
pub mod store;
pub mod summaries;
pub mod timeline;
pub mod wal;

pub use frame::Frame;
pub use header::{FileHeader, HEADER_SIZE};
pub use migration::MigrationEngine;
pub use observations::{
    ObservationFilter, ObservationsStore, QueryOptions as ObsQueryOptions, StoredObservation,
};
pub use sdk_integration::{
    SdkIntegrationConfig, SdkIntegrationLayer, SdkSessionInfo, SessionCaptureResult,
};
pub use search::{SearchEngine, SearchResult, SearchResultType};
pub use session_manager::{
    ActiveSession, PendingMessage, SessionEvent, SessionManager, SessionManagerConfig,
};
pub use session_recovery::{
    MultiSessionManager, ProjectSessions, ProjectStats, RecoveredSession, RecoverySource,
    RecoveryStats, RecoveryStatus, SessionRecovery, SessionRecoveryConfig,
};
pub use sessions::{
    SessionFilter, SessionQueryOptions, SessionStatus, SessionsStore, StoredSession,
};
pub use store::MemStore;
pub use summaries::{StoredSummary, SummariesStore, SummaryFilter, SummaryQueryOptions};
pub use wal::Wal;
