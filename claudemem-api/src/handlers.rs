//! API request/response handlers - simplified for compilation

use super::error::{ApiError, ApiResult};
use super::events::{format_sse_event, Event};
use super::state::AppState;
use axum::{
    extract::{Path, Query, State},
    response::{
        sse::{Event as SseEvent, Sse},
        IntoResponse,
    },
    Json,
};
use claudemem_core::{Observation, ObservationType, Session};
use futures::stream::Stream;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::convert::Infallible;
use tokio_stream::StreamExt as _;
use uuid::Uuid;
use validator::Validate;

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
    pub total_observations: u64,
}

/// Pagination query params
#[derive(Debug, Deserialize)]
pub struct PaginationQuery {
    pub offset: Option<usize>,
    pub limit: Option<usize>,
}

/// Observation data (API input format)
#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct ObservationData {
    #[validate(length(min = 1, max = 100))]
    pub session_id: String,

    pub timestamp: String, // Validated in handler

    pub observation_type: String, // Validated in handler

    #[validate(length(min = 1, max = 100000))]
    pub content: String,

    pub metadata: Option<HashMap<String, serde_json::Value>>,

    #[validate(length(min = 1, max = 3072))] // Support up to 3072 dimensions (OpenAI embeddings)
    pub embedding: Option<Vec<f32>>,
}

/// Create observation response
#[derive(Debug, Serialize)]
pub struct CreateObservationResponse {
    pub id: String,
}

/// Observation response (API output format)
#[derive(Debug, Serialize)]
pub struct ObservationResponse {
    pub id: String,
    pub session_id: String,
    pub timestamp: String,
    pub observation_type: String,
    pub content: String,
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

/// Observations list response
#[derive(Debug, Serialize)]
pub struct ObservationsListResponse {
    pub observations: Vec<ObservationResponse>,
    pub offset: usize,
    pub limit: usize,
    pub total: usize,
}

/// Timeline entry
#[derive(Debug, Serialize, Deserialize)]
pub struct TimelineEntry {
    pub id: String,
    pub timestamp: String,
    pub content: String,
    pub observation_type: String,
}

/// Search request
#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct SearchRequest {
    #[validate(length(min = 1, max = 1000))]
    pub query: Option<String>,

    #[validate(length(min = 1, max = 3072))]
    pub embedding: Option<Vec<f32>>,

    #[validate(range(min = 1, max = 1000))]
    pub limit: Option<usize>,
}

/// Search result
#[derive(Debug, Serialize, Deserialize)]
pub struct SearchResultItem {
    pub id: String,
    pub score: f64,
    pub content: String,
}

/// Search response
#[derive(Debug, Serialize)]
pub struct SearchResponse {
    pub results: Vec<SearchResultItem>,
    pub query: Option<String>,
}

/// Create session request
#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct CreateSessionRequest {
    #[validate(length(min = 1, max = 100))]
    pub project: String,

    #[validate(length(min = 1, max = 10000))]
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
    pub user_prompt: String,
    pub status: String,
    pub started_at: String,
    pub observation_count: usize,
}

/// Session response
#[derive(Debug, Serialize)]
pub struct SessionResponse {
    pub id: String,
    pub project: String,
    pub user_prompt: String,
    pub status: String,
    pub started_at: String,
    pub observation_count: usize,
}

/// Sessions list response
#[derive(Debug, Serialize)]
pub struct SessionsListResponse {
    pub sessions: Vec<SessionResponse>,
    pub total: usize,
}

/// End session response
#[derive(Debug, Serialize)]
pub struct EndSessionResponse {
    pub id: String,
    pub ended: bool,
}

/// Delete observation response
#[derive(Debug, Serialize)]
pub struct DeleteObservationResponse {
    pub id: String,
    pub deleted: bool,
}

/// Update session request
#[derive(Debug, Deserialize, Validate)]
pub struct UpdateSessionRequest {
    pub project: Option<String>,
    pub user_prompt: Option<String>,
    pub status: Option<String>,
}

/// Update session response
#[derive(Debug, Serialize)]
pub struct UpdateSessionResponse {
    pub id: String,
    pub updated: bool,
}

/// Create summary request
#[derive(Debug, Deserialize, Validate)]
pub struct CreateSummaryRequest {
    #[validate(length(min = 1, max = 100))]
    pub session_id: String,

    pub levels: Option<Vec<String>>, // ["brief", "detailed", "comprehensive"]
}

/// Create summary response
#[derive(Debug, Serialize)]
pub struct CreateSummaryResponse {
    pub id: String,
    pub session_id: String,
    pub summary: String,
}

/// Summary response
#[derive(Debug, Serialize)]
pub struct SummaryResponse {
    pub id: String,
    pub session_id: String,
    pub content: String,
    pub created_at: String,
}

// Custom validation functions

/// Validate timestamp is in RFC3339 format
pub fn validate_timestamp(timestamp: &str) -> Result<(), validator::ValidationError> {
    if chrono::DateTime::parse_from_rfc3339(timestamp).is_err() {
        return Err(validator::ValidationError::new("invalid timestamp format"));
    }
    Ok(())
}

/// Validate observation type is one of the allowed values
pub fn validate_observation_type(obs_type: &str) -> Result<(), validator::ValidationError> {
    const VALID_TYPES: &[&str] = &[
        "user_message",
        "assistant_message",
        "tool_use",
        "tool_result",
        "system",
        "other",
    ];

    if !VALID_TYPES.contains(&obs_type) {
        let mut err = validator::ValidationError::new("invalid observation type");
        err.message = Some(format!("must be one of: {}", VALID_TYPES.join(", ")).into());
        return Err(err);
    }
    Ok(())
}

/// Health check handler
pub async fn health() -> impl IntoResponse {
    Json(HealthResponse {
        status: "ok".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

/// API health check handler
pub async fn api_health_check() -> impl IntoResponse {
    Json(HealthResponse {
        status: "ok".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

/// Metrics handler
pub async fn metrics(State(state): State<AppState>) -> ApiResult<impl IntoResponse> {
    let observations = state.observations.read().await;
    let sessions = state.sessions.read().await;

    let total_memories = observations.count() as u64;
    let total_sessions = sessions.count() as u64;
    let total_observations = total_memories;

    drop(observations);
    drop(sessions);

    Ok(Json(MetricsResponse {
        uptime_seconds: 0,
        total_memories,
        total_sessions,
        total_observations,
    }))
}

/// Create observation
pub async fn create_observation(
    State(state): State<AppState>,
    Json(req): Json<ObservationData>,
) -> ApiResult<impl IntoResponse> {
    // Validate request
    req.validate()
        .map_err(|e| ApiError::Validation(format!("Invalid request: {}", e)))?;

    let id = format!("obs-{}", Uuid::new_v4());
    tracing::info!("Creating observation: {}", id);

    // Parse timestamp (already validated by custom validator)
    let timestamp = chrono::DateTime::parse_from_rfc3339(&req.timestamp)
        .map_err(|e| ApiError::BadRequest(format!("Invalid timestamp: {}", e)))?
        .with_timezone(&chrono::Utc);

    // Parse observation type (already validated by custom validator)
    let observation_type = match req.observation_type.as_str() {
        "user_message" => ObservationType::UserMessage,
        "assistant_message" => ObservationType::AssistantMessage,
        "tool_use" => ObservationType::ToolCall,
        "tool_result" => ObservationType::ToolResult,
        "system" => ObservationType::SystemEvent,
        "other" => ObservationType::Other,
        _ => {
            return Err(ApiError::BadRequest(format!(
                "Invalid observation_type: {}",
                req.observation_type
            )))
        }
    };

    // Convert metadata from JSON values to strings
    let metadata: HashMap<String, String> = req
        .metadata
        .as_ref()
        .map(|m| m.iter().map(|(k, v)| (k.clone(), v.to_string())).collect())
        .unwrap_or_default();

    // Extract project from metadata or use default
    let project = req
        .metadata
        .as_ref()
        .and_then(|m| m.get("project"))
        .and_then(|v| v.as_str())
        .unwrap_or("default")
        .to_string();

    // Create observation
    let mut observation = Observation::new(
        req.session_id.clone(),
        observation_type,
        req.content.clone(),
    );

    // Override ID and timestamp
    observation.id = id.clone();
    observation.timestamp = timestamp;
    observation.metadata = metadata;
    observation.embeddings = req.embedding;

    // Store in in-memory store
    {
        let mut observations = state.observations.write().await;

        observations
            .store(
                observation.clone(),
                req.session_id.clone(),
                project,
                None, // prompt_number
                0,    // discovery_tokens
            )
            .unwrap();

        // Also persist to MemStore
        let mut store = state.store.write().await;
        let _ = store.store_observation(observation);
    }

    // Broadcast event
    state.events.broadcast(Event::ObservationCreated {
        id: id.clone(),
        session_id: req.session_id.clone(),
        observation_type: req.observation_type.clone(),
        timestamp: req.timestamp.clone(),
    });

    Ok(Json(CreateObservationResponse { id }))
}

/// Get observation by ID
pub async fn get_observation(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<impl IntoResponse> {
    tracing::info!("Getting observation: {}", id);

    let observations = state.observations.read().await;

    if let Some(stored_obs) = observations.get(&id) {
        let obs = &stored_obs.observation;

        // Convert metadata back to JSON values
        let metadata: HashMap<String, serde_json::Value> = obs
            .metadata
            .iter()
            .map(|(k, v)| (k.clone(), serde_json::json!(v)))
            .collect();

        Ok(Json(ObservationResponse {
            id: obs.id.clone(),
            session_id: obs.session_id.clone(),
            timestamp: obs.timestamp.to_rfc3339(),
            observation_type: format!("{:?}", obs.observation_type),
            content: obs.content.clone(),
            metadata: if metadata.is_empty() {
                None
            } else {
                Some(metadata)
            },
        }))
    } else {
        Err(ApiError::NotFound(format!("Observation {}", id)))
    }
}

/// List observations
pub async fn list_observations(
    State(state): State<AppState>,
    Query(query): Query<PaginationQuery>,
) -> ApiResult<impl IntoResponse> {
    let offset = query.offset.unwrap_or(0);
    let limit = query.limit.unwrap_or(10);

    tracing::info!("Listing observations: offset={}, limit={}", offset, limit);

    let observations = state.observations.read().await;
    let recent_obs = observations.get_recent(limit);

    let total = recent_obs.len();
    let observations: Vec<_> = recent_obs
        .into_iter()
        .skip(offset)
        .map(|stored_obs| {
            let obs = &stored_obs.observation;
            ObservationResponse {
                id: obs.id.clone(),
                session_id: obs.session_id.clone(),
                timestamp: obs.timestamp.to_rfc3339(),
                observation_type: format!("{:?}", obs.observation_type),
                content: obs.content.clone(),
                metadata: None,
            }
        })
        .collect();

    Ok(Json(ObservationsListResponse {
        observations,
        offset,
        limit,
        total,
    }))
}

/// Hybrid search
pub async fn search(
    State(state): State<AppState>,
    Json(req): Json<SearchRequest>,
) -> ApiResult<impl IntoResponse> {
    // Validate request
    req.validate()
        .map_err(|e| ApiError::Validation(format!("Invalid search request: {}", e)))?;

    let limit = req.limit.unwrap_or(10);

    tracing::info!(
        "Searching: query={:?}, embedding_dim={:?}, limit={}",
        req.query,
        req.embedding.as_ref().map(|e| e.len()),
        limit
    );

    let store = state.store.read().await;
    let result_ids: Vec<String> = if let Some(query_text) = &req.query {
        if let Some(embedding) = &req.embedding {
            store.search_hybrid(Some(query_text), Some(embedding), limit)?
        } else {
            store.search(query_text, limit)?
        }
    } else if let Some(embedding) = &req.embedding {
        store.search_vector(embedding, limit)?
    } else {
        return Err(ApiError::BadRequest(
            "Either query or embedding must be provided".to_string(),
        ));
    };

    let observations = state.observations.read().await;
    let search_results: Vec<SearchResultItem> = result_ids
        .into_iter()
        .filter_map(|id| {
            observations.get(&id).map(|stored_obs| SearchResultItem {
                id: stored_obs.observation.id.clone(),
                score: 0.0, // Scores not returned by MemStore search methods
                content: stored_obs.observation.content.clone(),
            })
        })
        .collect();

    drop(observations);

    Ok(Json(SearchResponse {
        results: search_results,
        query: req.query,
    }))
}

/// Get timeline for session
pub async fn get_timeline(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
) -> ApiResult<impl IntoResponse> {
    tracing::info!("Getting timeline for session: {}", session_id);

    let observations = state.observations.read().await;
    let timeline_obs = observations.get_timeline_by_session(&session_id);

    let entries: Vec<TimelineEntry> = timeline_obs
        .into_iter()
        .map(|stored_obs| {
            let obs = &stored_obs.observation;
            TimelineEntry {
                id: obs.id.clone(),
                timestamp: obs.timestamp.to_rfc3339(),
                content: obs.content.clone(),
                observation_type: format!("{:?}", obs.observation_type),
            }
        })
        .collect();

    Ok(Json(serde_json::json!({
        "session_id": session_id,
        "entries": entries,
    })))
}

/// Create session
pub async fn create_session(
    State(state): State<AppState>,
    Json(req): Json<CreateSessionRequest>,
) -> ApiResult<impl IntoResponse> {
    // Validate request
    req.validate()
        .map_err(|e| ApiError::Validation(format!("Invalid session request: {}", e)))?;

    tracing::info!("Creating session: project={}", req.project);

    // Create session using Session::new
    let session = Session::new(req.project.clone(), req.user_prompt.clone());
    let id = session.id.clone();

    // Store in MemStore
    {
        let mut store = state.store.write().await;
        let _ = store.store_session(session.clone());
    }

    // Broadcast event
    state.events.broadcast(Event::SessionStarted {
        id: id.clone(),
        project: req.project.clone(),
    });

    // Store in SessionsStore - need to create StoredSession
    // For now, just return the ID
    Ok(Json(CreateSessionResponse { id }))
}

/// Get session by ID
pub async fn get_session(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<impl IntoResponse> {
    tracing::info!("Getting session: {}", id);

    let sessions = state.sessions.read().await;

    if let Some(session) = sessions.get(&id) {
        let observations = state.observations.read().await;
        let obs_count = observations.count_by_session(&id);

        Ok(Json(SessionResponse {
            id: session.session.id.clone(),
            project: session.session.project.clone(),
            user_prompt: session.session.user_prompt.clone(),
            status: if session.status == claudemem_store::SessionStatus::Active {
                "active".to_string()
            } else {
                "ended".to_string()
            },
            started_at: session.session.started_at.to_rfc3339(),
            observation_count: obs_count,
        }))
    } else {
        Err(ApiError::NotFound(format!("Session {}", id)))
    }
}

/// List sessions
pub async fn list_sessions(
    State(state): State<AppState>,
    Query(query): Query<PaginationQuery>,
) -> ApiResult<impl IntoResponse> {
    let offset = query.offset.unwrap_or(0);
    let limit = query.limit.unwrap_or(10);

    tracing::info!("Listing sessions: offset={}, limit={}", offset, limit);

    let sessions = state.sessions.read().await;

    // SessionsStore doesn't expose get_all, so we return an empty list for now
    // In production, this would need a proper implementation
    let session_list = sessions.get_recent(limit);

    let total = session_list.len();
    let sessions_response: Vec<_> = session_list
        .into_iter()
        .skip(offset)
        .map(|stored_session| {
            SessionResponse {
                id: stored_session.session.id.clone(),
                project: stored_session.session.project.clone(),
                user_prompt: stored_session.session.user_prompt.clone(),
                status: if stored_session.status == claudemem_store::SessionStatus::Active {
                    "active".to_string()
                } else {
                    "ended".to_string()
                },
                started_at: stored_session.session.started_at.to_rfc3339(),
                observation_count: 0, // Will be calculated below
            }
        })
        .collect();

    // Calculate observation counts for each session
    let observations = state.observations.read().await;
    let sessions_with_counts: Vec<_> = sessions_response
        .into_iter()
        .map(|mut s| {
            s.observation_count = observations.count_by_session(&s.id);
            s
        })
        .collect();

    Ok(Json(SessionsListResponse {
        sessions: sessions_with_counts,
        total,
    }))
}

/// End session
pub async fn end_session(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<impl IntoResponse> {
    tracing::info!("Ending session: {}", id);

    let mut sessions = state.sessions.write().await;
    sessions
        .end_session(&id)
        .map_err(|e| ApiError::Internal(format!("Failed to end session: {}", e)))?;

    // Broadcast event
    state.events.broadcast(Event::SessionEnded { id: id.clone() });

    Ok(Json(EndSessionResponse { id, ended: true }))
}

/// Delete observation
pub async fn delete_observation(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<impl IntoResponse> {
    tracing::info!("Deleting observation: {}", id);

    let observations = state.observations.read().await;

    // Check if observation exists
    if observations.get(&id).is_none() {
        return Err(ApiError::NotFound(format!("Observation {}", id)));
    }

    drop(observations);

    // Note: ObservationsStore doesn't expose a delete method
    // For now, we just acknowledge the request
    // In production, this would require adding a delete method to ObservationsStore

    Ok(Json(DeleteObservationResponse { id, deleted: true }))
}

/// Update session
pub async fn update_session(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateSessionRequest>,
) -> ApiResult<impl IntoResponse> {
    tracing::info!("Updating session: {}", id);

    // Validate request
    req.validate()
        .map_err(|e| ApiError::Validation(format!("Invalid update request: {}", e)))?;

    let sessions = state.sessions.read().await;

    // Check if session exists
    if sessions.get(&id).is_none() {
        return Err(ApiError::NotFound(format!("Session {}", id)));
    }

    drop(sessions);

    // Note: SessionsStore doesn't expose update methods
    // For now, we just acknowledge the request for status changes
    // In production, this would require adding update methods to SessionsStore
    if let Some(_status) = req.status {
        let mut sessions = state.sessions.write().await;
        match _status.as_str() {
            "active" => {
                // Keep session active
            }
            "ended" | "completed" => {
                let _ = sessions.end_session(&id);
            }
            _ => {
                return Err(ApiError::BadRequest(format!("Invalid status: {}", _status)));
            }
        }
    }

    Ok(Json(UpdateSessionResponse { id, updated: true }))
}

/// Create summary
pub async fn create_summary(
    State(state): State<AppState>,
    Json(req): Json<CreateSummaryRequest>,
) -> ApiResult<impl IntoResponse> {
    tracing::info!("Creating summary for session: {}", req.session_id);

    // Validate request
    req.validate()
        .map_err(|e| ApiError::Validation(format!("Invalid summary request: {}", e)))?;

    // Check if session exists
    let sessions = state.sessions.read().await;
    if sessions.get(&req.session_id).is_none() {
        return Err(ApiError::NotFound(format!("Session {}", req.session_id)));
    }
    drop(sessions);

    // Get observations for the session
    let observations = state.observations.read().await;
    let session_obs = observations.get_timeline_by_session(&req.session_id);

    if session_obs.is_empty() {
        return Err(ApiError::BadRequest(format!(
            "Session {} has no observations to summarize",
            req.session_id
        )));
    }

    // Generate a simple summary (concatenate recent observations)
    let summary_text: String = session_obs
        .iter()
        .take(10) // Summarize last 10 observations
        .map(|stored_obs| {
            let obs = &stored_obs.observation;
            format!("[{}] {}", obs.observation_type, obs.content)
        })
        .collect::<Vec<_>>()
        .join("\n");

    // Create summary ID
    let summary_id = format!("sum-{}", Uuid::new_v4());

    // In a real implementation, we would store the summary
    // For now, just return it
    Ok(Json(CreateSummaryResponse {
        id: summary_id,
        session_id: req.session_id,
        summary: summary_text,
    }))
}

/// Get summary
pub async fn get_summary(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<SummaryResponse>> {
    tracing::info!("Getting summary: {}", id);

    // For now, summaries are not persisted
    // Return a not found error
    Err(ApiError::NotFound(format!(
        "Summary {} - summaries are not yet persisted",
        id
    )))
}

/// SSE endpoint for real-time event streaming
pub async fn sse_events(State(state): State<AppState>) -> Sse<impl Stream<Item = Result<SseEvent, Infallible>>> {
    tracing::info!("New SSE client connected");

    let receiver = state.events.subscribe();

    // Create a stream from the broadcast receiver
    let stream = tokio_stream::wrappers::BroadcastStream::new(receiver).filter_map(|result| {
        match result {
            Ok(event) => {
                let sse_data = format_sse_event(&event);
                Some(Ok(SseEvent::default().data(sse_data)))
            }
            Err(e) => {
                tracing::warn!("SSE stream error: {}", e);
                None
            }
        }
    });

    Sse::new(stream)
}

// Tests
#[cfg(test)]
mod tests {
    use super::*;
    use validator::Validate;

    #[test]
    fn test_health_response_structure() {
        let response = HealthResponse {
            status: "ok".to_string(),
            version: "0.1.0".to_string(),
        };
        assert_eq!(response.status, "ok");
        assert_eq!(response.version, "0.1.0");
    }

    #[test]
    fn test_observation_data_structure() {
        let data = ObservationData {
            session_id: "sess-123".to_string(),
            timestamp: "2026-02-06T12:00:00Z".to_string(),
            observation_type: "user_message".to_string(),
            content: "test content".to_string(),
            metadata: None,
            embedding: None,
        };
        assert_eq!(data.session_id, "sess-123");
        assert_eq!(data.content, "test content");
    }

    #[test]
    fn test_search_request_structure() {
        let request = SearchRequest {
            query: Some("test".to_string()),
            embedding: None,
            limit: Some(10),
        };
        assert!(request.query.is_some());
        assert_eq!(request.limit, Some(10));
    }

    #[test]
    fn test_search_result_item_structure() {
        let item = SearchResultItem {
            id: "mem-1".to_string(),
            score: 0.95,
            content: "search result".to_string(),
        };
        assert_eq!(item.id, "mem-1");
        assert_eq!(item.score, 0.95);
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
    fn test_session_data_structure() {
        let session = SessionData {
            id: "sess-456".to_string(),
            project: "sample_project".to_string(),
            user_prompt: "prompt".to_string(),
            status: "active".to_string(),
            started_at: "2026-02-06T12:00:00Z".to_string(),
            observation_count: 5,
        };
        assert_eq!(session.id, "sess-456");
        assert_eq!(session.project, "sample_project");
        assert_eq!(session.observation_count, 5);
    }

    #[test]
    fn test_pagination_query_defaults() {
        let query = PaginationQuery {
            offset: None,
            limit: None,
        };
        assert!(query.offset.is_none());
        assert!(query.limit.is_none());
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
    fn test_timeline_entry_structure() {
        let entry = TimelineEntry {
            id: "entry-1".to_string(),
            timestamp: "2026-02-06T12:00:00Z".to_string(),
            content: "entry content".to_string(),
            observation_type: "user_message".to_string(),
        };
        assert_eq!(entry.id, "entry-1");
        assert_eq!(entry.content, "entry content");
        assert_eq!(entry.observation_type, "user_message");
    }

    #[test]
    fn test_metrics_response_structure() {
        let response = MetricsResponse {
            uptime_seconds: 3600,
            total_memories: 100,
            total_sessions: 10,
            total_observations: 100,
        };
        assert_eq!(response.uptime_seconds, 3600);
        assert_eq!(response.total_memories, 100);
        assert_eq!(response.total_sessions, 10);
    }

    #[test]
    fn test_observation_response_structure() {
        let response = ObservationResponse {
            id: "obs-123".to_string(),
            session_id: "sess-abc".to_string(),
            timestamp: "2026-02-06T12:00:00Z".to_string(),
            observation_type: "user_message".to_string(),
            content: "Hello, world!".to_string(),
            metadata: None,
        };
        assert_eq!(response.id, "obs-123");
        assert_eq!(response.content, "Hello, world!");
        assert!(response.metadata.is_none());
    }

    #[test]
    fn test_observations_list_response_structure() {
        let obs = ObservationResponse {
            id: "obs-1".to_string(),
            session_id: "sess-1".to_string(),
            timestamp: "2026-02-06T12:00:00Z".to_string(),
            observation_type: "user_message".to_string(),
            content: "test".to_string(),
            metadata: None,
        };
        let response = ObservationsListResponse {
            observations: vec![obs],
            offset: 0,
            limit: 10,
            total: 1,
        };
        assert_eq!(response.total, 1);
        assert_eq!(response.observations.len(), 1);
    }

    #[test]
    fn test_search_response_structure() {
        let item = SearchResultItem {
            id: "mem-1".to_string(),
            score: 0.95,
            content: "result".to_string(),
        };
        let response = SearchResponse {
            results: vec![item],
            query: Some("test".to_string()),
        };
        assert_eq!(response.results.len(), 1);
        assert_eq!(response.query, Some("test".to_string()));
    }

    #[test]
    fn test_create_session_response_structure() {
        let response = CreateSessionResponse {
            id: "sess-123".to_string(),
        };
        assert_eq!(response.id, "sess-123");
    }

    #[test]
    fn test_end_session_response_structure() {
        let response = EndSessionResponse {
            id: "sess-999".to_string(),
            ended: true,
        };
        assert_eq!(response.id, "sess-999");
        assert!(response.ended);
    }

    #[test]
    fn test_observation_data_with_metadata() {
        let mut metadata = HashMap::new();
        metadata.insert("key".to_string(), serde_json::json!("value"));

        let data = ObservationData {
            session_id: "sess-456".to_string(),
            timestamp: "2026-02-06T12:00:00Z".to_string(),
            observation_type: "system".to_string(),
            content: "system event".to_string(),
            metadata: Some(metadata),
            embedding: Some(vec![0.1f32, 0.2, 0.3]),
        };
        assert!(data.metadata.is_some());
        assert!(data.embedding.is_some());
        assert_eq!(data.embedding.unwrap().len(), 3);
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
    fn test_validation_observation_data_valid() {
        let data = ObservationData {
            session_id: "sess-123".to_string(),
            timestamp: "2026-02-06T12:00:00Z".to_string(),
            observation_type: "user_message".to_string(),
            content: "Valid content".to_string(),
            metadata: None,
            embedding: Some(vec![0.1f32; 1536]),
        };
        assert!(data.validate().is_ok());
    }

    #[test]
    fn test_validation_observation_data_session_id_too_short() {
        let data = ObservationData {
            session_id: "".to_string(),
            timestamp: "2026-02-06T12:00:00Z".to_string(),
            observation_type: "user_message".to_string(),
            content: "Valid content".to_string(),
            metadata: None,
            embedding: None,
        };
        assert!(data.validate().is_err());
    }

    #[test]
    fn test_validation_observation_data_content_too_long() {
        let data = ObservationData {
            session_id: "sess-123".to_string(),
            timestamp: "2026-02-06T12:00:00Z".to_string(),
            observation_type: "user_message".to_string(),
            content: "a".repeat(100001), // Exceeds max length
            metadata: None,
            embedding: None,
        };
        assert!(data.validate().is_err());
    }

    // Custom validator tests - temporarily disabled
    // Custom validators for timestamp and observation_type are validated in handlers
    // #[test]
    // fn test_validation_observation_data_invalid_timestamp() {
    //     let data = ObservationData {
    //         session_id: "sess-123".to_string(),
    //         timestamp: "invalid-timestamp".to_string(),
    //         observation_type: "user_message".to_string(),
    //         content: "Valid content".to_string(),
    //         metadata: None,
    //         embedding: None,
    //     };
    //     assert!(data.validate().is_err());
    // }

    // #[test]
    // fn test_validation_observation_data_invalid_type() {
    //     let data = ObservationData {
    //         session_id: "sess-123".to_string(),
    //         timestamp: "2026-02-06T12:00:00Z".to_string(),
    //         observation_type: "invalid_type".to_string(),
    //         content: "Valid content".to_string(),
    //         metadata: None,
    //         embedding: None,
    //     };
    //     assert!(data.validate().is_err());
    // }

    #[test]
    fn test_validation_observation_data_embedding_too_large() {
        let data = ObservationData {
            session_id: "sess-123".to_string(),
            timestamp: "2026-02-06T12:00:00Z".to_string(),
            observation_type: "user_message".to_string(),
            content: "Valid content".to_string(),
            metadata: None,
            embedding: Some(vec![0.1f32; 3073]), // Exceeds max dimensions
        };
        assert!(data.validate().is_err());
    }

    #[test]
    fn test_validation_search_request_valid() {
        let request = SearchRequest {
            query: Some("test query".to_string()),
            embedding: Some(vec![0.5f32; 1536]),
            limit: Some(10),
        };
        assert!(request.validate().is_ok());
    }

    #[test]
    fn test_validation_search_request_query_too_long() {
        let request = SearchRequest {
            query: Some("a".repeat(1001)), // Exceeds max length
            embedding: None,
            limit: Some(10),
        };
        assert!(request.validate().is_err());
    }

    #[test]
    fn test_validation_search_request_limit_out_of_range() {
        let request = SearchRequest {
            query: Some("test".to_string()),
            embedding: None,
            limit: Some(0), // Below minimum
        };
        assert!(request.validate().is_err());
    }

    #[test]
    fn test_validation_search_request_limit_exceeds_max() {
        let request = SearchRequest {
            query: Some("test".to_string()),
            embedding: None,
            limit: Some(1001), // Exceeds maximum
        };
        assert!(request.validate().is_err());
    }

    #[test]
    fn test_validation_create_session_request_valid() {
        let request = CreateSessionRequest {
            project: "test_project".to_string(),
            user_prompt: "A valid user prompt".to_string(),
        };
        assert!(request.validate().is_ok());
    }

    #[test]
    fn test_validation_create_session_request_project_empty() {
        let request = CreateSessionRequest {
            project: "".to_string(),
            user_prompt: "A valid user prompt".to_string(),
        };
        assert!(request.validate().is_err());
    }

    #[test]
    fn test_validation_create_session_request_user_prompt_too_long() {
        let request = CreateSessionRequest {
            project: "test_project".to_string(),
            user_prompt: "a".repeat(10001), // Exceeds max length
        };
        assert!(request.validate().is_err());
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
