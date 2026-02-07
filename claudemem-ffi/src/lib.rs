//! ClaudeMem FFI Bindings
//!
//! Node.js FFI bindings using napi-rs for zero-copy performance.
//!
//! ## Features
//! - Async/await support with Tokio runtime
//! - Zero-copy data transfer where possible
//! - TypeScript type definitions auto-generated
//! - Cross-platform builds (macOS, Linux, Windows)

pub mod lifecycle;
pub mod memory;
pub mod search;
pub mod session;
pub mod types;

pub use lifecycle::*;
pub use memory::*;
pub use search::*;
pub use session::*;
pub use types::*;
