//! ClaudeMem HTTP API
//!
//! REST API built with Axum for memory operations.

pub mod routes;
pub mod handlers;
pub mod middleware;
pub mod error;
pub mod state;

pub use routes::create_router;
pub use state::AppState;
pub use error::{ApiError, ApiResult};
