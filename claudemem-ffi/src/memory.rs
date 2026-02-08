//! Memory and observation operations via FFI

use crate::store_manager::{with_observations, with_observations_mut, with_store_write};
use crate::types::{MemoryObject, MetadataEntry, ObservationData, ObservationObject};
use claudemem_core::{Memory, Observation, ObservationType};
use napi_derive::napi;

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
        "system_event" => ObservationType::SystemEvent,
        _ => {
            return Err(napi::Error::from_reason(format!(
                "Unknown observation type: {}",
                data.observation_type
            )))
        }
    };

    // Create observation
    let mut observation = Observation::new(session_id.clone(), obs_type, data.content);

    // Add metadata
    if let Some(ref metadata_entries) = data.metadata {
        for entry in metadata_entries {
            observation = observation.with_metadata(entry.key.clone(), entry.value.clone());
        }
    }

    // Add embeddings
    if let Some(embeddings_f64) = data.embeddings {
        let embeddings_f32: Vec<f32> = embeddings_f64.into_iter().map(|v| v as f32).collect();
        observation = observation.with_embeddings(embeddings_f32);
    }

    let obs_id = observation.id.to_string();

    // Extract project from metadata or use default
    let project = data
        .metadata
        .as_ref()
        .and_then(|entries| {
            entries
                .iter()
                .find(|e| e.key == "project")
                .map(|e| e.value.clone())
        })
        .unwrap_or_else(|| "default".to_string());

    // Clone for dual storage
    let obs_for_memstore = observation.clone();
    let obs_for_cache = observation.clone();

    // Store to MemStore (persistent storage)
    with_store_write(|store| {
        store
            .store_observation(obs_for_memstore)
            .map_err(|e| napi::Error::from_reason(format!("Failed to store observation: {}", e)))?;
        Ok(())
    })
    .await?;

    // Also store to ObservationsStore (in-memory cache for get_observation)
    with_observations_mut(|obs_store| {
        obs_store
            .store(
                obs_for_cache,
                session_id.clone(),
                project,
                None, // prompt_number
                0,    // discovery_tokens
            )
            .map_err(|e| napi::Error::from_reason(format!("Failed to cache observation: {}", e)))?;
        Ok(())
    })
    .await?;

    Ok(obs_id)
}

/// Get an observation by ID
///
/// Returns the observation or null if not found
#[napi]
pub async fn get_observation(id: String) -> napi::Result<Option<ObservationObject>> {
    tracing::info!("FFI: get_observation called with id={}", id);

    with_observations(|obs_store| {
        if let Some(stored_obs) = obs_store.get(&id) {
            Ok(Some(ObservationObject {
                id: stored_obs.observation.id.to_string(),
                timestamp: stored_obs.created_at_epoch,
                session_id: stored_obs.session_id.clone(),
                observation_type: format!("{:?}", stored_obs.observation.observation_type),
                content: stored_obs.observation.content.clone(),
                metadata: stored_obs
                    .observation
                    .metadata
                    .iter()
                    .map(|(k, v)| MetadataEntry {
                        key: k.clone(),
                        value: v.clone(),
                    })
                    .collect(),
                has_embeddings: stored_obs.observation.embeddings.is_some(),
            }))
        } else {
            Ok(None)
        }
    })
    .await
}

/// Create a memory
///
/// Returns the memory ID
#[napi]
pub async fn create_memory(
    memory_type: String,
    content: String,
    tags: Vec<String>,
) -> napi::Result<String> {
    tracing::info!(
        "FFI: create_memory called with type={}, content_length={}, tags={:?}",
        memory_type,
        content.len(),
        tags
    );

    use claudemem_core::MemoryType;

    // Parse memory type
    let mem_type = match memory_type.as_str() {
        "pattern" => MemoryType::Pattern,
        "decision" => MemoryType::Decision,
        "fix" => MemoryType::Fix,
        "context" => MemoryType::Context,
        _ => MemoryType::Context, // Default to context
    };

    // Create memory
    let memory = Memory::new(mem_type, content, tags);

    let mem_id = memory.id.to_string();

    // Store to MemStore
    with_store_write(|store| {
        store
            .store_memory(&memory)
            .map_err(|e| napi::Error::from_reason(format!("Failed to create memory: {}", e)))?;
        Ok(mem_id.clone())
    })
    .await
}

/// Get a memory by ID
///
/// Returns the memory or null if not found
#[napi]
pub async fn get_memory(id: String) -> napi::Result<Option<MemoryObject>> {
    tracing::info!("FFI: get_memory called with id={}", id);

    // MemStore.get_memory currently returns None (TODO in store.rs)
    // When MemStore implements retrieval, we can call:
    // with_store_read(|store| {
    //     store.get_memory(&id)
    //         .map_err(|e| napi::Error::from_reason(format!("Failed to get memory: {}", e)))
    // }).await

    Ok(None)
}

/// Delete a memory
///
/// Returns true if deleted, false if not found
#[napi]
pub async fn delete_memory(id: String) -> napi::Result<bool> {
    tracing::info!("FFI: delete_memory called with id={}", id);

    // MemStore does not yet support deletion (needs implementation in store.rs)
    // When MemStore implements deletion, we can call:
    // with_store_write(|store| {
    //     store.delete_memory(&id)
    //         .map_err(|e| napi::Error::from_reason(format!("Failed to delete memory: {}", e)))
    // }).await

    Ok(false) // Not found / not implemented
}

/// List all memories
///
/// Returns all memories (optionally filtered by type)
#[napi]
pub async fn list_memories(memory_type: Option<String>) -> napi::Result<Vec<MemoryObject>> {
    tracing::info!("FFI: list_memories called with type={:?}", memory_type);

    // MemStore does not yet support listing (needs implementation in store.rs)
    // When MemStore implements listing, we can call:
    // with_store_read(|store| {
    //     store.list_memories(memory_type.as_deref())
    //         .map_err(|e| napi::Error::from_reason(format!("Failed to list memories: {}", e)))
    //         .map(|memories| memories.into_iter().map(...).collect())
    // }).await

    Ok(vec![]) // Empty list / not implemented
}
