//! Memory and observation operations via FFI

use napi_derive::napi;
use crate::types::{ObservationData, ObservationObject, MemoryObject};
use claudemem_core::{Observation, ObservationType};

/// Capture an observation
///
/// Returns the observation ID
#[napi]
pub async fn capture_observation(
    session_id: String,
    data: ObservationData,
) -> napi::Result<String> {
    tracing::info!(
        "FFI: capture_observation called for session={}, type={}",
        session_id,
        data.observation_type
    );
    
    // Parse observation type
    let obs_type = match data.observation_type.as_str() {
        "tool_use" => ObservationType::ToolUse,
        "user_message" => ObservationType::UserMessage,
        "assistant_message" => ObservationType::AssistantMessage,
        "system" => ObservationType::SystemEvent,
        _ => {
            return Err(napi::Error::from_reason(
                format!("Unknown observation type: {}", data.observation_type)
            ))
        }
    };
    
    // Create observation
    let mut observation = Observation::new(
        session_id.clone(),
        obs_type,
        data.content,
    );
    
    // Add metadata
    if let Some(metadata_entries) = data.metadata {
        for entry in metadata_entries {
            observation = observation.with_metadata(entry.key, entry.value);
        }
    }
    
    // Add embeddings
    if let Some(embeddings_f64) = data.embeddings {
        let embeddings_f32: Vec<f32> = embeddings_f64.into_iter().map(|v| v as f32).collect();
        observation = observation.with_embeddings(embeddings_f32);
    }
    
    let obs_id = observation.id.to_string();
    
    // TODO: Store to MemStore
    tracing::debug!("Created observation: {}", obs_id);
    
    Ok(obs_id)
}

/// Get an observation by ID
///
/// Returns the observation or null if not found
#[napi]
pub async fn get_observation(id: String) -> napi::Result<Option<ObservationObject>> {
    tracing::info!("FFI: get_observation called with id={}", id);
    
    // TODO: Retrieve from MemStore
    // For now, return a mock observation
    
    Ok(Some(ObservationObject {
        id: id.clone(),
        timestamp: chrono::Utc::now().timestamp_millis(),
        session_id: "sess-mock".to_string(),
        observation_type: "tool_use".to_string(),
        content: "Mock observation content".to_string(),
        metadata: vec![],
        has_embeddings: false,
    }))
}

/// Create a memory
///
/// Returns the memory ID
#[napi]
pub async fn create_memory(
    memory_type: String,
    _content: String,
    _tags: Vec<String>,
) -> napi::Result<String> {
    tracing::info!("FFI: create_memory called with type={}", memory_type);
    
    // TODO: Parse memory type and create Memory
    // TODO: Store to MemStore
    
    Ok(format!("mem-{}", uuid::Uuid::new_v4()))
}

/// Get a memory by ID
///
/// Returns the memory or null if not found
#[napi]
pub async fn get_memory(id: String) -> napi::Result<Option<MemoryObject>> {
    tracing::info!("FFI: get_memory called with id={}", id);
    
    // TODO: Retrieve from MemStore
    Ok(None)
}

/// Delete a memory
///
/// Returns true if deleted, false if not found
#[napi]
pub async fn delete_memory(id: String) -> napi::Result<bool> {
    tracing::info!("FFI: delete_memory called with id={}", id);
    
    // TODO: Delete from MemStore
    Ok(false)
}

/// List all memories
///
/// Returns all memories (optionally filtered by type)
#[napi]
pub async fn list_memories(memory_type: Option<String>) -> napi::Result<Vec<MemoryObject>> {
    tracing::info!("FFI: list_memories called with type={:?}", memory_type);
    
    // TODO: Retrieve from MemStore
    Ok(vec![])
}
