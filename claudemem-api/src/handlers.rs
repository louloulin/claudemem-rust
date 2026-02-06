//! API request/response handlers

use super::error::{ApiError, ApiResult};
use super::state::AppState;
use axum::{
    extract::{Path, Query, State},
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Health check response
#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
}

/// Metrics response
#[derive(Debug, Serialize)]
pub struct MetricsResponse {
    pub uptime_seconds: u64,
    pub total_memories: u64,
    pub total_sessions: u64,
}

/// Pagination query params
#[derive(Debug, Deserialize)]
pub struct PaginationQuery {
    pub offset: Option<usize>,
    pub limit: Option<usize>,
}

/// Observation data
#[derive(Debug, Deserialize, Serialize)]
pub struct ObservationData {
    pub session_id: String,
    pub timestamp: String,
    pub observation_type: String,
    pub content: String,
    pub metadata: Option<HashMap<String, serde_json::Value>>,
    pub embedding: Option<Vec<f32>>,
}

/// Create observation response
#[derive(Debug, Serialize)]
pub struct CreateObservationResponse {
    pub id: String,
}

/// Timeline entry
#[derive(Debug, Serialize, Deserialize)]
pub struct TimelineEntry {
    pub id: String,
    pub timestamp: String,
    pub content: String,
}

/// Search request
#[derive(Debug, Serialize, Deserialize)]
pub struct SearchRequest {
    pub query: Option<String>,
    pub embedding: Option<Vec<f32>>,
    pub limit: Option<usize>,
}

/// Search result
#[derive(Debug, Serialize, Deserialize)]
pub struct SearchResultItem {
    pub id: String,
    pub score: f64,
    pub content: String,
}

/// Create session request
#[derive(Debug, Serialize, Deserialize)]
pub struct CreateSessionRequest {
    pub project: String,
    pub user_prompt: String,
}

/// Create session response
#[derive(Debug, Serialize)]
pub struct CreateSessionResponse {
    pub id: String,
}

/// Session data
#[derive(Debug, Serialize, Deserialize)]
pub struct SessionData {
    pub id: String,
    pub project: String,
    pub created_at: String,
}

/// Health check handler
pub async fn health() -> impl IntoResponse {
    Json(HealthResponse {
        status: "ok".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

/// Metrics handler
pub async fn metrics(State(_state): State<AppState>) -> ApiResult<impl IntoResponse> {
    // TODO: Get actual metrics from store
    Ok(Json(MetricsResponse {
        uptime_seconds: 0,
        total_memories: 0,
        total_sessions: 0,
    }))
}

/// Create observation
pub async fn create_observation(
    State(_state): State<AppState>,
    Json(_req): Json<ObservationData>,
) -> ApiResult<impl IntoResponse> {
    // TODO: Store observation using MemStore
    let id = format!("obs-{}", Uuid::new_v4());
    tracing::info!("Creating observation: {}", id);

    Ok(Json(CreateObservationResponse { id }))
}

/// Get observation by ID
pub async fn get_observation(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<impl IntoResponse> {
    tracing::info!("Getting observation: {}", id);

    // TODO: Retrieve from store
    if id.starts_with("obs-") {
        Ok(Json(serde_json::json!({
            "id": id,
            "content": "Sample observation content",
        })))
    } else {
        Err(ApiError::NotFound(format!("Observation {}", id)))
    }
}

/// List observations
pub async fn list_observations(
    State(_state): State<AppState>,
    Query(query): Query<PaginationQuery>,
) -> ApiResult<impl IntoResponse> {
    let offset = query.offset.unwrap_or(0);
    let limit = query.limit.unwrap_or(10);

    tracing::info!("Listing observations: offset={}, limit={}", offset, limit);

    // TODO: Retrieve from store
    Ok(Json(serde_json::json!({
        "observations": [],
        "offset": offset,
        "limit": limit,
        "total": 0,
    })))
}

/// Hybrid search
pub async fn search(
    State(_state): State<AppState>,
    Json(req): Json<SearchRequest>,
) -> ApiResult<impl IntoResponse> {
    let limit = req.limit.unwrap_or(10);

    tracing::info!(
        "Searching: query={:?}, embedding_dim={:?}, limit={}",
        req.query,
        req.embedding.as_ref().map(|e| e.len()),
        limit
    );

    // TODO: Perform actual search using MemStore
    Ok(Json(serde_json::json!({
        "results": [],
        "query": req.query,
    })))
}

/// Get timeline for session
pub async fn get_timeline(
    State(_state): State<AppState>,
    Path(session_id): Path<String>,
) -> ApiResult<impl IntoResponse> {
    tracing::info!("Getting timeline for session: {}", session_id);

    // TODO: Retrieve timeline from store
    Ok(Json(serde_json::json!({
        "session_id": session_id,
        "entries": [],
    })))
}

/// Create session
pub async fn create_session(
    State(_state): State<AppState>,
    Json(req): Json<CreateSessionRequest>,
) -> ApiResult<impl IntoResponse> {
    tracing::info!("Creating session: project={}", req.project);

    let id = format!("sess-{}", Uuid::new_v4());

    // TODO: Store session using MemStore

    Ok(Json(CreateSessionResponse { id }))
}

/// Get session by ID
pub async fn get_session(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<impl IntoResponse> {
    tracing::info!("Getting session: {}", id);

    // TODO: Retrieve from store
    if id.starts_with("sess-") {
        Ok(Json(serde_json::json!({
            "id": id,
            "project": "sample-project",
        })))
    } else {
        Err(ApiError::NotFound(format!("Session {}", id)))
    }
}

/// End session
pub async fn end_session(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<impl IntoResponse> {
    tracing::info!("Ending session: {}", id);

    // TODO: Update session in store
    Ok(Json(serde_json::json!({
        "id": id,
        "ended": true,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health_response_structure() {
        let response = HealthResponse {
            status: "ok".to_string(),
            version: "1.0.0".to_string(),
        };

        assert_eq!(response.status, "ok");
        assert_eq!(response.version, "1.0.0");
    }

    #[test]
    fn test_health_response_serialization() {
        let response = HealthResponse {
            status: "ok".to_string(),
            version: "1.0.0".to_string(),
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("\"status\":\"ok\""));
        assert!(json.contains("\"version\":\"1.0.0\""));
    }

    #[test]
    fn test_metrics_response_structure() {
        let metrics = MetricsResponse {
            uptime_seconds: 3600,
            total_memories: 100,
            total_sessions: 10,
        };

        assert_eq!(metrics.uptime_seconds, 3600);
        assert_eq!(metrics.total_memories, 100);
        assert_eq!(metrics.total_sessions, 10);
    }

    #[test]
    fn test_metrics_response_serialization() {
        let metrics = MetricsResponse {
            uptime_seconds: 3600,
            total_memories: 100,
            total_sessions: 10,
        };

        let json = serde_json::to_string(&metrics).unwrap();
        assert!(json.contains("\"uptime_seconds\":3600"));
        assert!(json.contains("\"total_memories\":100"));
        assert!(json.contains("\"total_sessions\":10"));
    }

    #[test]
    fn test_pagination_query_defaults() {
        let query = PaginationQuery {
            offset: None,
            limit: None,
        };

        assert_eq!(query.offset, None);
        assert_eq!(query.limit, None);
    }

    #[test]
    fn test_pagination_query_values() {
        let query = PaginationQuery {
            offset: Some(10),
            limit: Some(20),
        };

        assert_eq!(query.offset, Some(10));
        assert_eq!(query.limit, Some(20));
    }

    #[test]
    fn test_observation_data_structure() {
        let data = ObservationData {
            session_id: "sess-123".to_string(),
            timestamp: "2026-02-06T12:00:00Z".to_string(),
            observation_type: "tool_use".to_string(),
            content: "test content".to_string(),
            metadata: None,
            embedding: None,
        };

        assert_eq!(data.session_id, "sess-123");
        assert_eq!(data.observation_type, "tool_use");
        assert!(data.metadata.is_none());
        assert!(data.embedding.is_none());
    }

    #[test]
    fn test_observation_data_with_metadata_and_embedding() {
        let mut metadata = HashMap::new();
        metadata.insert("tool".to_string(), serde_json::json!("test_tool"));
        metadata.insert("exit_code".to_string(), serde_json::json!(0));

        let embedding = vec![0.1f32, 0.2, 0.3];

        let data = ObservationData {
            session_id: "sess-456".to_string(),
            timestamp: "2026-02-06T12:00:00Z".to_string(),
            observation_type: "user_message".to_string(),
            content: "message with metadata".to_string(),
            metadata: Some(metadata),
            embedding: Some(embedding),
        };

        assert!(data.metadata.is_some());
        assert!(data.embedding.is_some());
        assert_eq!(data.embedding.unwrap().len(), 3);
    }

    #[test]
    fn test_observation_data_serialization() {
        let data = ObservationData {
            session_id: "sess-789".to_string(),
            timestamp: "2026-02-06T12:00:00Z".to_string(),
            observation_type: "assistant_message".to_string(),
            content: "assistant response".to_string(),
            metadata: None,
            embedding: None,
        };

        let json = serde_json::to_string(&data).unwrap();
        assert!(json.contains("\"session_id\":\"sess-789\""));
        assert!(json.contains("\"observation_type\":\"assistant_message\""));
    }

    #[test]
    fn test_create_observation_response_structure() {
        let response = CreateObservationResponse {
            id: "obs-123".to_string(),
        };

        assert_eq!(response.id, "obs-123");
    }

    #[test]
    fn test_create_observation_response_serialization() {
        let response = CreateObservationResponse {
            id: "obs-456".to_string(),
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("\"id\":\"obs-456\""));
    }

    #[test]
    fn test_timeline_entry_structure() {
        let entry = TimelineEntry {
            id: "entry-1".to_string(),
            timestamp: "2026-02-06T12:00:00Z".to_string(),
            content: "entry content".to_string(),
        };

        assert_eq!(entry.id, "entry-1");
        assert_eq!(entry.content, "entry content");
    }

    #[test]
    fn test_search_request_structure() {
        let request = SearchRequest {
            query: Some("test query".to_string()),
            embedding: Some(vec![0.1f32, 0.2]),
            limit: Some(20),
        };

        assert!(request.query.is_some());
        assert!(request.embedding.is_some());
        assert_eq!(request.limit, Some(20));
    }

    #[test]
    fn test_search_request_defaults() {
        let request = SearchRequest {
            query: None,
            embedding: None,
            limit: None,
        };

        assert!(request.query.is_none());
        assert!(request.embedding.is_none());
        assert!(request.limit.is_none());
    }

    #[test]
    fn test_search_result_item_structure() {
        let item = SearchResultItem {
            id: "mem-1".to_string(),
            score: 0.95,
            content: "search result content".to_string(),
        };

        assert_eq!(item.id, "mem-1");
        assert_eq!(item.score, 0.95);
        assert_eq!(item.content, "search result content");
    }

    #[test]
    fn test_search_result_item_serialization() {
        let item = SearchResultItem {
            id: "mem-2".to_string(),
            score: 0.87,
            content: "another result".to_string(),
        };

        let json = serde_json::to_string(&item).unwrap();
        assert!(json.contains("\"id\":\"mem-2\""));
        assert!(json.contains("\"score\":0.87"));
    }

    #[test]
    fn test_create_session_request_structure() {
        let request = CreateSessionRequest {
            project: "test_project".to_string(),
            user_prompt: "test prompt".to_string(),
        };

        assert_eq!(request.project, "test_project");
        assert_eq!(request.user_prompt, "test prompt");
    }

    #[test]
    fn test_create_session_request_serialization() {
        let request = CreateSessionRequest {
            project: "my_project".to_string(),
            user_prompt: "my prompt".to_string(),
        };

        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("\"project\":\"my_project\""));
        assert!(json.contains("\"user_prompt\":\"my prompt\""));

        // Test deserialization
        let deserialized: CreateSessionRequest = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.project, request.project);
        assert_eq!(deserialized.user_prompt, request.user_prompt);
    }

    #[test]
    fn test_create_session_response_structure() {
        let response = CreateSessionResponse {
            id: "sess-123".to_string(),
        };

        assert_eq!(response.id, "sess-123");
    }

    #[test]
    fn test_session_data_structure() {
        let session = SessionData {
            id: "sess-456".to_string(),
            project: "sample_project".to_string(),
            created_at: "2026-02-06T12:00:00Z".to_string(),
        };

        assert_eq!(session.id, "sess-456");
        assert_eq!(session.project, "sample_project");
        assert_eq!(session.created_at, "2026-02-06T12:00:00Z");
    }

    #[test]
    fn test_session_data_serialization() {
        let session = SessionData {
            id: "sess-789".to_string(),
            project: "another_project".to_string(),
            created_at: "2026-02-06T12:00:00Z".to_string(),
        };

        let json = serde_json::to_string(&session).unwrap();
        assert!(json.contains("\"id\":\"sess-789\""));
        assert!(json.contains("\"project\":\"another_project\""));

        let deserialized: SessionData = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.id, session.id);
        assert_eq!(deserialized.project, session.project);
    }

    #[test]
    fn test_observation_data_with_empty_metadata() {
        let data = ObservationData {
            session_id: "sess-empty".to_string(),
            timestamp: "2026-02-06T12:00:00Z".to_string(),
            observation_type: "system".to_string(),
            content: "system event".to_string(),
            metadata: Some(HashMap::new()),
            embedding: None,
        };

        assert!(data.metadata.is_some());
        let meta = data.metadata.unwrap();
        assert_eq!(meta.len(), 0);
    }

    #[test]
    fn test_observation_data_with_large_embedding() {
        let embedding: Vec<f32> = (0..1536).map(|i| i as f32 * 0.001).collect();

        let data = ObservationData {
            session_id: "sess-emb".to_string(),
            timestamp: "2026-02-06T12:00:00Z".to_string(),
            observation_type: "user_message".to_string(),
            content: "message with large embedding".to_string(),
            metadata: None,
            embedding: Some(embedding),
        };

        assert!(data.embedding.is_some());
        assert_eq!(data.embedding.unwrap().len(), 1536);
    }

    #[test]
    fn test_search_request_with_only_query() {
        let request = SearchRequest {
            query: Some("text search".to_string()),
            embedding: None,
            limit: Some(10),
        };

        assert!(request.query.is_some());
        assert!(request.embedding.is_none());
        assert_eq!(request.limit, Some(10));
    }

    #[test]
    fn test_search_request_with_only_embedding() {
        let embedding = vec![0.5f32; 768];

        let request = SearchRequest {
            query: None,
            embedding: Some(embedding),
            limit: None,
        };

        assert!(request.query.is_none());
        assert!(request.embedding.is_some());
        assert_eq!(request.embedding.unwrap().len(), 768);
    }
}

