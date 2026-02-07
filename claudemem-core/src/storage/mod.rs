//! Storage abstractions for Claude-Mem
//!
//! This module provides trait-based storage abstractions that allow multiple
//! storage backends (Memvid .cmem files, SQLite, in-memory for testing).

pub mod error;
pub mod migration;
pub mod traits;

pub use error::{StorageError, StorageResult};
pub use migration::{Migration, MigrationError, MigrationRegistry, SchemaVersion};
pub use traits::{
    ObservationStore, SearchBackend, SearchResult, SearchResultType, SessionStore, Storage,
    SummaryStore, TimelineQuery,
};
