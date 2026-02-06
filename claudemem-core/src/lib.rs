//! Claude-Mem Core Types
//!
//! This crate provides the foundational data structures and traits for the Claude-Mem system,
//! including observations, summaries, sessions, and memory types.

pub mod observation;
pub mod summary;
pub mod session;
pub mod memory;
pub mod event;
pub mod hooks;
pub mod adapters;
pub mod handlers;
pub mod parsers;
pub mod storage;

pub use observation::{Observation, ObservationType, ObservationId};
pub use summary::{Summary, SummaryId};
pub use session::{Session, SessionId};
pub use memory::{Memory, MemoryType};
pub use event::{Event, EventBus, Topic};
pub use hooks::{Hook, HookContext, HookError, HookRegistry, HookResponse, HookType, Result};
pub use adapters::{Adapter, AdapterError, AdapterResult, ClaudeCodeAdapter, CursorAdapter, RawInputAdapter};
pub use handlers::{
    Handler, HandlerError, HandlerOutput, HandlerResult,
    UserMessageHandler, ContextBuilderHandler, SummarizeHandler, SessionInitHandler
};
pub use parsers::{
    TranscriptParser, Transcript, TranscriptEvent, TranscriptMetadata, TranscriptError
};
pub use storage::{
    StorageError, StorageResult,
    ObservationStore, SessionStore, SummaryStore,
    TimelineQuery, SearchBackend, SearchResult, SearchResultType, Storage
};
