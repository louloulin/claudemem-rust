//! Session operations via FFI

use napi_derive::napi;
use crate::types::SessionObject;
use claudemem_core::Session;

/// Create a new session
///
/// Returns the session ID
#[napi]
pub async fn create_session(
    project: String,
    user_prompt: String,
) -> napi::Result<String> {
    tracing::info!(
        "FFI: create_session called for project={}, prompt_length={}",
        project,
        user_prompt.len()
    );
    
    // Create session
    let session = Session::new(project.clone(), user_prompt);
    let session_id = session.id.to_string();
    
    // TODO: Store to MemStore
    
    Ok(session_id)
}

/// Get a session by ID
///
/// Returns the session or null if not found
#[napi]
pub async fn get_session(id: String) -> napi::Result<Option<SessionObject>> {
    tracing::info!("FFI: get_session called with id={}", id);
    
    // TODO: Retrieve from MemStore
    Ok(None)
}

/// End a session
///
/// Marks the session as complete
#[napi]
pub async fn end_session(session_id: String) -> napi::Result<()> {
    tracing::info!("FFI: end_session called with session_id={}", session_id);
    
    // TODO: Update session in MemStore with ended_at timestamp
    
    Ok(())
}

/// List all sessions
///
/// Returns all sessions (optionally filtered by project)
#[napi]
pub async fn list_sessions(project: Option<String>) -> napi::Result<Vec<SessionObject>> {
    tracing::info!("FFI: list_sessions called with project={:?}", project);
    
    // TODO: Retrieve from MemStore
    Ok(vec![])
}
