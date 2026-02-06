//! API route definitions

use axum::{
    Router,
    routing::{get, post},
};
use super::{handlers, state::AppState, middleware};

/// Create the API router
pub fn create_router(state: AppState) -> Router {
    Router::new()
        // Health & metrics
        .route("/health", get(handlers::health))
        .route("/metrics", get(handlers::metrics))

        // Observations
        .route("/api/observations", get(handlers::list_observations).post(handlers::create_observation))
        .route("/api/observations/:id", get(handlers::get_observation))

        // Search
        .route("/api/search", post(handlers::search))
        .route("/api/timeline/:session_id", get(handlers::get_timeline))

        // Sessions
        .route("/api/sessions", post(handlers::create_session))
        .route("/api/sessions/:id", get(handlers::get_session))

        // Middleware
        .layer(axum::middleware::from_fn(middleware::logging_middleware))
        .layer(tower_http::cors::CorsLayer::permissive())
        .with_state(state)
}
