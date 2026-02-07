//! Session operations via FFI

use crate::store_manager::{with_sessions, with_sessions_mut, with_store_write};
use crate::types::SessionObject;
use claudemem_core::Session;
use napi_derive::napi;

/// Create a new session
///
/// Returns the session ID
#[napi]
pub async fn create_session(project: String, user_prompt: String) -> napi::Result<String> {
    tracing::info!(
        "FFI: create_session called for project={}, prompt_length={}",
        project,
        user_prompt.len()
    );

    // Create session
    let session = Session::new(project.clone(), user_prompt);
    let session_id = session.id.to_string();
    let project_clone = project.clone();

    // Store to MemStore (persistent storage)
    with_store_write(|store| {
        store
            .store_session(session.clone())
            .map_err(|e| napi::Error::from_reason(format!("Failed to create session: {}", e)))?;
        Ok(session_id.clone())
    })
    .await?;

    // Also store in SessionsStore for quick retrieval (in-memory cache)
    // Use session_id as both content_session_id and then update memory_session_id
    with_sessions_mut(|sessions| {
        // Create the session entry (indexed by content_session_id)
        sessions.create_or_get(
            session_id.clone(), // use memory_session_id as content_session_id for FFI
            project_clone,
            session.user_prompt.clone(),
        ).map_err(|e| napi::Error::from_reason(format!("Failed to cache session: {}", e)))?;

        // Now update the memory_session_id mapping so get_by_memory_session_id works
        sessions.update_memory_session_id(&session_id, session_id.clone())
            .map_err(|e| napi::Error::from_reason(format!("Failed to update memory session ID: {}", e)))?;

        Ok(())
    }).await?;

    Ok(session_id)
}

/// Get a session by ID
///
/// Returns the session or null if not found
#[napi]
pub async fn get_session(id: String) -> napi::Result<Option<SessionObject>> {
    tracing::info!("FFI: get_session called with id={}", id);

    with_sessions(|sessions| {
        if let Some(stored) = sessions.get_by_memory_session_id(&id) {
            Ok(Some(SessionObject {
                id: stored.session.id.to_string(),
                project: stored.session.project.clone(),
                user_prompt: stored.session.user_prompt.clone(),
                started_at: stored.session.started_at.timestamp_millis(),
                ended_at: stored.session.ended_at.map(|dt| dt.timestamp_millis()),
                observation_count: 0, // TODO: Get actual count
            }))
        } else {
            Ok(None)
        }
    })
    .await
}

/// End a session
///
/// Marks the session as complete
#[napi]
pub async fn end_session(session_id: String) -> napi::Result<()> {
    tracing::info!("FFI: end_session called with session_id={}", session_id);

    with_sessions_mut(|sessions| {
        sessions
            .end_session_by_content_id(&session_id)
            .map_err(|e| napi::Error::from_reason(format!("Failed to end session: {}", e)))
    })
    .await
}

/// List all sessions
///
/// Returns all sessions (optionally filtered by project)
#[napi]
pub async fn list_sessions(project: Option<String>) -> napi::Result<Vec<SessionObject>> {
    tracing::info!("FFI: list_sessions called with project={:?}", project);

    with_sessions(|sessions| {
        let all_sessions = sessions.get_recent(1000); // Get up to 1000 sessions

        let filtered: Vec<SessionObject> = all_sessions
            .into_iter()
            .filter(|s| {
                if let Some(ref proj) = project {
                    &s.session.project == proj
                } else {
                    true
                }
            })
            .map(|s| SessionObject {
                id: s.session.id.to_string(),
                project: s.session.project.clone(),
                user_prompt: s.session.user_prompt.clone(),
                started_at: s.session.started_at.timestamp_millis(),
                ended_at: s.session.ended_at.map(|dt| dt.timestamp_millis()),
                observation_count: 0,
            })
            .collect();

        Ok(filtered)
    })
    .await
}

/// Get active sessions
///
/// Returns only sessions that haven't been ended
#[napi]
pub async fn get_active_sessions() -> napi::Result<Vec<SessionObject>> {
    tracing::info!("FFI: get_active_sessions called");

    with_sessions(|sessions| {
        let all_sessions = sessions.get_recent(1000);

        let active: Vec<SessionObject> = all_sessions
            .into_iter()
            .filter(|s| s.session.ended_at.is_none())
            .map(|s| SessionObject {
                id: s.session.id.to_string(),
                project: s.session.project.clone(),
                user_prompt: s.session.user_prompt.clone(),
                started_at: s.session.started_at.timestamp_millis(),
                ended_at: None,
                observation_count: 0,
            })
            .collect();

        Ok(active)
    })
    .await
}
