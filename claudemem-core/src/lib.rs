//! Claude-Mem Core Types
//!
//! This crate provides the foundational data structures and traits for the Claude-Mem system,
//! including observations, summaries, sessions, and memory types.

pub mod adapters;
pub mod event;
pub mod handlers;
pub mod hooks;
pub mod memory;
pub mod observation;
pub mod observation_capture;
pub mod parsers;
pub mod providers;
pub mod session;
pub mod session_id;
pub mod storage;
pub mod summary;

pub use adapters::{
    Adapter, AdapterError, AdapterResult, ClaudeCodeAdapter, CursorAdapter, RawInputAdapter,
};
pub use event::{Event, EventBus, Topic};
pub use handlers::{
    ContextBuilderHandler, Handler, HandlerError, HandlerOutput, HandlerResult, SessionInitHandler,
    SummarizeHandler, UserMessageHandler,
};
pub use hooks::{Hook, HookContext, HookError, HookRegistry, HookResponse, HookType, Result};
pub use memory::{Memory, MemoryType};
pub use observation::{Observation, ObservationId, ObservationType};
pub use observation_capture::{
    ObservationBuilder, ObservationContext, ObservationFactory, PerformanceMetrics,
    TokenCount, TimingInfo, ToolCall, ToolResult, ToolStatus,
};
pub use parsers::{
    Transcript, TranscriptError, TranscriptEvent, TranscriptMetadata, TranscriptParser,
};
pub use session::{Session, SessionId};
pub use session_id::{
    ExternalIdInfo, SessionIdError, SessionIdManager, UnifiedSessionId,
};
pub use providers::{
    AIProvider, ChatMessage, ChatRequest, ChatResponse, FinishReason,
    MessageRole, ProviderConfig, ProviderError, ProviderManager, ProviderType,
    TokenUsage, ClaudeProvider, GeminiProvider, OpenRouterProvider,
};
pub use storage::{
    ObservationStore, SearchBackend, SearchResult, SearchResultType, SessionStore, Storage,
    StorageError, StorageResult, SummaryStore, TimelineQuery,
};
pub use summary::{Summary, SummaryId};
