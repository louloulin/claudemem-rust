//! API route definitions

use super::{handlers, middleware, openapi, state::AppState};
use axum::{
    routing::{get, post},
    Router,
};
use tower_http::services::ServeDir;

/// Create the API router
pub fn create_router(state: AppState) -> Router {
    Router::new()
        // Health & metrics
        .route("/health", get(handlers::health))
        .route("/metrics", get(handlers::metrics))
        .route("/api/health", get(handlers::api_health_check))
        // OpenAPI spec
        .route("/api-docs/openapi.json", get(openapi::openapi_spec))
        // Observations
        .route(
            "/api/observations",
            get(handlers::list_observations).post(handlers::create_observation),
        )
        .route(
            "/api/observations/:id",
            get(handlers::get_observation).delete(handlers::delete_observation),
        )
        // Search
        .route("/api/search", post(handlers::search))
        .route("/api/timeline/:session_id", get(handlers::get_timeline))
        // Sessions
        .route(
            "/api/sessions",
            get(handlers::list_sessions).post(handlers::create_session),
        )
        .route(
            "/api/sessions/:id",
            get(handlers::get_session)
                .put(handlers::update_session)
                .delete(handlers::end_session),
        )
        // Summaries
        .route("/api/summaries", post(handlers::create_summary))
        .route("/api/summaries/:id", get(handlers::get_summary))
        // Server-Sent Events
        .route("/api/events", get(handlers::sse_events))
        // Static files for Web UI
        .fallback_service(ServeDir::new("static"))
        // Middleware
        .layer(axum::middleware::from_fn(middleware::logging_middleware))
        .layer(tower_http::cors::CorsLayer::permissive())
        .with_state(state)
}
