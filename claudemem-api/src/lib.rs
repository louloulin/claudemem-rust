//! ClaudeMem HTTP API
//!
//! REST API built with Axum for memory operations.

pub mod error;
pub mod events;
pub mod handlers;
pub mod middleware;
pub mod openapi;
pub mod routes;
pub mod state;

pub use error::{ApiError, ApiResult};
pub use events::{Event, EventBroadcaster};
pub use openapi::openapi_spec;
pub use routes::create_router;
pub use state::AppState;
