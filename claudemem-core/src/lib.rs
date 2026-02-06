//! Claude-Mem Core Types
//!
//! This crate provides the foundational data structures and traits for the Claude-Mem system,
//! including observations, summaries, sessions, and memory types.

pub mod observation;
pub mod summary;
pub mod session;
pub mod memory;
pub mod event;

pub use observation::{Observation, ObservationType, ObservationId};
pub use summary::{Summary, SummaryId};
pub use session::{Session, SessionId};
pub use memory::{Memory, MemoryType};
pub use event::{Event, EventBus, Topic};
