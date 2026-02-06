//! Storage abstractions for Claude-Mem
//!
//! This module provides trait-based storage abstractions that allow multiple
//! storage backends (Memvid .cmem files, SQLite, in-memory for testing).

pub mod traits;
pub mod error;
pub mod migration;

pub use error::{StorageError, StorageResult};
pub use traits::{
    ObservationStore, SessionStore, SummaryStore,
    TimelineQuery, SearchBackend, SearchResult, SearchResultType, Storage
};
pub use migration::{SchemaVersion, Migration, MigrationRegistry, MigrationError};
