//! API route definitions

use axum::{
    Router,
    routing::{delete, get, post, put},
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
        .route("/api/observations/:id", get(handlers::get_observation).delete(handlers::delete_observation))

        // Search
        .route("/api/search", post(handlers::search))
        .route("/api/timeline/:session_id", get(handlers::get_timeline))

        // Sessions
        .route("/api/sessions", post(handlers::create_session))
        .route("/api/sessions/:id", get(handlers::get_session).put(handlers::update_session).delete(handlers::end_session))

        // Summaries
        .route("/api/summaries", post(handlers::create_summary))
        .route("/api/summaries/:id", get(handlers::get_summary))

        // Middleware
        .layer(axum::middleware::from_fn(middleware::logging_middleware))
        .layer(tower_http::cors::CorsLayer::permissive())
        .with_state(state)
}
