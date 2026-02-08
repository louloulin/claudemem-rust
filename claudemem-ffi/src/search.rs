//! Search operations via FFI

use crate::store_manager::{with_observations, with_store_read};
use crate::types::{SearchResult, TimelineEntry};
use napi_derive::napi;

/// Search memories by text query
///
/// Returns ranked search results (IDs only for now)
#[napi]
pub async fn search_memories(query: String, top_k: u32) -> napi::Result<Vec<SearchResult>> {
    tracing::info!(
        "FFI: search_memories called with query={}, top_k={}",
        query,
        top_k
    );

    let ids = with_store_read(|store| {
        store
            .search(&query, top_k as usize)
            .map_err(|e| napi::Error::from_reason(format!("Search failed: {}", e)))
    })
    .await?;

    // Convert to SearchResult with minimal data
    // TODO: Enhance once MemStore returns full results with scores
    let results = ids
        .into_iter()
        .map(|id| SearchResult {
            id,
            score: 1.0,
            preview: "(preview not yet available)".to_string(),
            memory_type: "observation".to_string(),
            tags: vec![],
            created: chrono::Utc::now().format("%Y-%m-%d").to_string(),
        })
        .collect();

    Ok(results)
}

/// Search memories by vector similarity
///
/// Note: napi-rs doesn't support Vec<f32> directly, so we use Vec<f64>
#[napi]
pub async fn search_vector(embedding: Vec<f64>, top_k: u32) -> napi::Result<Vec<SearchResult>> {
    tracing::info!(
        "FFI: search_vector called with dim={}, top_k={}",
        embedding.len(),
        top_k
    );

    // Convert f64 to f32
    let embedding_f32: Vec<f32> = embedding.into_iter().map(|v| v as f32).collect();

    let ids = with_store_read(|store| {
        store
            .search_vector(&embedding_f32, top_k as usize)
            .map_err(|e| napi::Error::from_reason(format!("Vector search failed: {}", e)))
    })
    .await?;

    // Convert to SearchResult
    let results = ids
        .into_iter()
        .map(|id| SearchResult {
            id,
            score: 1.0,
            preview: "(preview not yet available)".to_string(),
            memory_type: "observation".to_string(),
            tags: vec![],
            created: chrono::Utc::now().format("%Y-%m-%d").to_string(),
        })
        .collect();

    Ok(results)
}

/// Hybrid search (text + vector)
///
/// Combines BM25 and vector search
#[napi]
pub async fn search_hybrid(
    query: String,
    embedding: Vec<f64>,
    top_k: u32,
) -> napi::Result<Vec<SearchResult>> {
    tracing::info!(
        "FFI: search_hybrid called with query={}, dim={}, top_k={}",
        query,
        embedding.len(),
        top_k
    );

    // Convert f64 to f32
    let embedding_f32: Vec<f32> = embedding.into_iter().map(|v| v as f32).collect();

    let ids = with_store_read(|store| {
        store
            .search_hybrid(Some(&query), Some(&embedding_f32), top_k as usize)
            .map_err(|e| napi::Error::from_reason(format!("Hybrid search failed: {}", e)))
    })
    .await?;

    // Convert to SearchResult
    let results = ids
        .into_iter()
        .map(|id| SearchResult {
            id,
            score: 1.0,
            preview: "(preview not yet available)".to_string(),
            memory_type: "observation".to_string(),
            tags: vec![],
            created: chrono::Utc::now().format("%Y-%m-%d").to_string(),
        })
        .collect();

    Ok(results)
}

/// Get timeline for a session
///
/// Returns chronologically ordered timeline entries
#[napi]
pub async fn get_timeline(session_id: String) -> napi::Result<Vec<TimelineEntry>> {
    tracing::info!("FFI: get_timeline called with session_id={}", session_id);

    // Use ObservationsStore instead of MemStore (which has TODO implementation)
    let observations = with_observations(|obs_store| {
        // Clone the observations since we can't return references from the closure
        Ok(obs_store
            .get_timeline_by_session(&session_id)
            .into_iter()
            .map(|o| o.clone())
            .collect::<Vec<_>>())
    })
    .await?;

    // Convert to TimelineEntry
    let entries = observations
        .into_iter()
        .map(|stored_obs| {
            let obs = stored_obs.observation.clone();
            TimelineEntry {
                timestamp: stored_obs.created_at_epoch,
                entry_type: obs.observation_type.to_string(),
                content: obs.content,
                metadata: if obs.metadata.is_empty() {
                    None
                } else {
                    Some(
                        obs.metadata
                            .into_iter()
                            .map(|(k, v)| crate::types::MetadataEntry { key: k, value: v })
                            .collect(),
                    )
                },
            }
        })
        .collect();

    Ok(entries)
}
