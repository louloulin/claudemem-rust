//! Claude-Mem specific hats for memory lifecycle management

use crate::hat::{EnhancedHat, Hat, HatInput, HatOutput, Topic};
use std::sync::Arc;

/// Create all claude-mem hats
pub fn create_claudemem_hats() -> Vec<Arc<dyn Hat>> {
    vec![
        Arc::new(observation_capture_hat()),
        Arc::new(compression_hat()),
        Arc::new(storage_hat()),
        Arc::new(retrieval_hat()),
        Arc::new(injection_hat()),
    ]
}

/// ObservationCaptureHat - Captures events with full context
///
/// Subscribes: tool.use, user.message, assistant.message
/// Publishes: observation.captured
fn observation_capture_hat() -> EnhancedHat {
    EnhancedHat::with_handler_fn(
        "observation_capture",
        "Captures events from Claude Code with full context",
        vec![
            Topic::new("tool.use"),
            Topic::new("user.message"),
            Topic::new("assistant.message"),
        ],
        vec![Topic::new("observation.captured")],
        "You are the Observation Capture Hat. Your job is to capture events from Claude Code with full context.

## Events You Handle
- tool.use: When Claude Code uses a tool
- user.message: When the user sends a message
- assistant.message: When Claude responds

## What to Capture
For each event, capture:
- Event type and timestamp
- Tool name and parameters (for tool.use)
- Message content (for messages)
- Project context (if available)
- Session ID (if available)
- Correlation ID for event chains

## Output
Publish 'observation.captured' event with:
- observation_id: UUID
- event_type: tool_use | user_message | assistant_message
- content: Event data
- metadata: Context information
- timestamp: ISO 8601
- correlation_id: For chaining",
        observation_capture_handler,
    )
}

fn observation_capture_handler(input: HatInput) -> anyhow::Result<HatOutput> {
    tracing::info!("ObservationCaptureHat handling event: {}", input.event);

    // In a real implementation, this would:
    // 1. Parse the event data
    // 2. Extract relevant context
    // 3. Create an Observation object
    // 4. Store it temporarily

    let observation_id = uuid::Uuid::new_v4().to_string();

    Ok(HatOutput {
        success: true,
        data: serde_json::json!({
            "observation_id": observation_id,
            "event_type": input.event,
            "timestamp": chrono::Utc::now().to_rfc3339(),
            "correlation_id": input.correlation_id,
        }),
        events: vec!["observation.captured".to_string()],
    })
}

/// CompressionHat - Compresses observations using Claude AI
///
/// Subscribes: observation.captured
/// Publishes: summary.created
fn compression_hat() -> EnhancedHat {
    EnhancedHat::with_handler_fn(
        "compression",
        "Compresses observations into summaries using Claude AI",
        vec![Topic::new("observation.captured")],
        vec![Topic::new("summary.created")],
        "You are the Compression Hat. Your job is to compress observations into concise summaries.

## Events You Handle
- observation.captured: New observations ready for compression

## Compression Strategy
When you accumulate enough observations (e.g., 10-20), compress them:
1. Identify key themes and patterns
2. Extract important decisions and actions
3. Remove redundant information
4. Create a structured summary

## Summary Format
- title: Brief descriptive title
- key_points: List of main points (3-7 items)
- observation_ids: References to compressed observations
- compression_ratio: Original vs compressed size
- timestamp: When compression was created

## AI Integration
You should call Claude API to generate high-quality summaries that:
- Preserve critical information
- Are semantically dense
- Can be used for RAG retrieval",
        compression_handler,
    )
}

fn compression_handler(_input: HatInput) -> anyhow::Result<HatOutput> {
    tracing::info!("CompressionHat handling event: observation.captured");

    // In a real implementation, this would:
    // 1. Accumulate observations
    // 2. Call Claude API for compression
    // 3. Create a Summary object
    // 4. Store the summary

    let summary_id = uuid::Uuid::new_v4().to_string();

    Ok(HatOutput {
        success: true,
        data: serde_json::json!({
            "summary_id": summary_id,
            "key_points": ["Point 1", "Point 2", "Point 3"],
            "compression_ratio": 0.3,
        }),
        events: vec!["summary.created".to_string()],
    })
}

/// StorageHat - Persists observations and summaries to ClaudeMemStore
///
/// Subscribes: observation.captured, summary.created
/// Publishes: data.committed
fn storage_hat() -> EnhancedHat {
    EnhancedHat::with_handler_fn(
        "storage",
        "Persists observations and summaries to ClaudeMemStore",
        vec![
            Topic::new("observation.captured"),
            Topic::new("summary.created"),
        ],
        vec![Topic::new("data.committed")],
        "You are the Storage Hat. Your job is to persist data to the ClaudeMemStore.

## Events You Handle
- observation.captured: New observations to store
- summary.created: New summaries to store

## Storage Strategy
1. Write to Write-Ahead Log (WAL) first for durability
2. Compress data using zstd
3. Update indexes:
   - Lexical index (Tantivy) for full-text search
   - Vector index (HNSW) for semantic search
   - Time index for timeline queries
4. Commit data to main storage
5. Update TOC (Table of Contents)

## Error Handling
- All writes MUST be crash-safe
- Use WAL for recovery
- Validate checksums on read
- Handle disk space errors

## Performance
- Batch writes when possible
- Async writes for non-blocking operations
- Compress before writing to reduce I/O",
        storage_handler,
    )
}

fn storage_handler(input: HatInput) -> anyhow::Result<HatOutput> {
    tracing::info!("StorageHat handling event: {}", input.event);

    // In a real implementation, this would:
    // 1. Serialize the data
    // 2. Write to WAL
    // 3. Compress with zstd
    // 4. Update all indexes
    // 5. Commit to storage

    Ok(HatOutput {
        success: true,
        data: serde_json::json!({
            "stored": true,
            "compression_ratio": 0.7,
        }),
        events: vec!["data.committed".to_string()],
    })
}

/// RetrievalHat - Performs hybrid search (lexical + semantic)
///
/// Subscribes: search.request
/// Publishes: search.results
fn retrieval_hat() -> EnhancedHat {
    EnhancedHat::with_handler_fn(
        "retrieval",
        "Performs hybrid search combining lexical and semantic search",
        vec![Topic::new("search.request")],
        vec![Topic::new("search.results")],
        "You are the Retrieval Hat. Your job is to perform hybrid search.

## Events You Handle
- search.request: Search queries from users

## Search Strategy (Hybrid)
1. **Lexical Search** (Tantivy):
   - BM25 ranking
   - Full-text matching
   - Fast keyword queries

2. **Semantic Search** (HNSW):
   - Vector similarity (Cosine)
   - Embedding-based matching
   - Conceptual queries

3. **Reciprocal Rank Fusion (RRF)**:
   - Combine both result sets
   - Weight: 50% lexical, 50% semantic
   - Re-rank by combined score

## Query Types
- Keyword query: Use lexical search
- Conceptual query: Use semantic search
- Hybrid query: Use both with RRF

## Output Format
- results: Array of matched memories/observations
- scores: Combined RRF scores
- rankings: Ordered by relevance
- metadata: Search timing, result counts",
        retrieval_handler,
    )
}

fn retrieval_handler(_input: HatInput) -> anyhow::Result<HatOutput> {
    tracing::info!("RetrievalHat handling event: search.request");

    // In a real implementation, this would:
    // 1. Parse the query
    // 2. Search Tantivy index (lexical)
    // 3. Search HNSW index (semantic)
    // 4. Combine results with RRF
    // 5. Return ranked results

    Ok(HatOutput {
        success: true,
        data: serde_json::json!({
            "results": [],
            "count": 0,
            "search_time_ms": 50,
        }),
        events: vec!["search.results".to_string()],
    })
}

/// InjectionHat - Formats search results for Claude Code injection
///
/// Subscribes: search.results
/// Publishes: context.injected
fn injection_hat() -> EnhancedHat {
    EnhancedHat::with_handler_fn(
        "injection",
        "Formats search results for injection into Claude Code context",
        vec![Topic::new("search.results")],
        vec![Topic::new("context.injected")],
        "You are the Injection Hat. Your job is to format search results for Claude Code.

## Events You Handle
- search.results: Ranked search results from RetrievalHat

## Injection Format
Format results for Claude Code using the structure:

```markdown
<context>
## Relevant Memories

### Memory 1: [title]
[content]

### Memory 2: [title]
[content]

...
</context>
```

## Ranking Strategy
- Most relevant first
- Group by theme/topic
- Limit to top 10-20 results
- Include metadata for traceability

## Token Management
- Target: 2000-4000 tokens
- Prioritize by RRF score
- Truncate if necessary
- Preserve critical information",
        injection_handler,
    )
}

fn injection_handler(_input: HatInput) -> anyhow::Result<HatOutput> {
    tracing::info!("InjectionHat handling event: search.results");

    // In a real implementation, this would:
    // 1. Parse search results
    // 2. Rank by relevance
    // 3. Format as markdown
    // 4. Manage token budget
    // 5. Return formatted context

    Ok(HatOutput {
        success: true,
        data: serde_json::json!({
            "context": "<context>\n## Relevant Memories\n\nNo results found.\n</context>",
            "token_count": 50,
        }),
        events: vec!["context.injected".to_string()],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_claudemem_hats() {
        let hats = create_claudemem_hats();
        assert_eq!(hats.len(), 5);

        let hat_names: Vec<&str> = hats.iter().map(|h| h.name()).collect();
        assert!(hat_names.contains(&"observation_capture"));
        assert!(hat_names.contains(&"compression"));
        assert!(hat_names.contains(&"storage"));
        assert!(hat_names.contains(&"retrieval"));
        assert!(hat_names.contains(&"injection"));
    }

    #[test]
    fn test_observation_capture_hat_subscriptions() {
        let hat = observation_capture_hat();
        assert!(hat.can_handle("tool.use"));
        assert!(hat.can_handle("user.message"));
        assert!(hat.can_handle("assistant.message"));
        assert!(!hat.can_handle("search.request"));
    }

    #[test]
    fn test_compression_hat_subscriptions() {
        let hat = compression_hat();
        assert!(hat.can_handle("observation.captured"));
        assert!(!hat.can_handle("tool.use"));
    }

    #[test]
    fn test_storage_hat_subscriptions() {
        let hat = storage_hat();
        assert!(hat.can_handle("observation.captured"));
        assert!(hat.can_handle("summary.created"));
        assert!(!hat.can_handle("tool.use"));
    }

    #[test]
    fn test_retrieval_hat_subscriptions() {
        let hat = retrieval_hat();
        assert!(hat.can_handle("search.request"));
        assert!(!hat.can_handle("observation.captured"));
    }

    #[test]
    fn test_injection_hat_subscriptions() {
        let hat = injection_hat();
        assert!(hat.can_handle("search.results"));
        assert!(!hat.can_handle("search.request"));
    }

    #[tokio::test]
    async fn test_observation_capture_handler() {
        let hat = observation_capture_hat();
        let input = HatInput {
            event: "tool.use".to_string(),
            data: serde_json::json!({"tool": "bash", "command": "ls"}),
            correlation_id: Some("test-correlation".to_string()),
        };

        let output = hat.execute(input).await.unwrap();
        assert!(output.success);
        assert!(output.data["observation_id"].is_string());
        assert_eq!(output.events, vec!["observation.captured"]);
    }

    #[tokio::test]
    async fn test_compression_handler() {
        let hat = compression_hat();
        let input = HatInput {
            event: "observation.captured".to_string(),
            data: serde_json::json!({"observation_id": "123"}),
            correlation_id: None,
        };

        let output = hat.execute(input).await.unwrap();
        assert!(output.success);
        assert!(output.data["summary_id"].is_string());
        assert_eq!(output.events, vec!["summary.created"]);
    }

    #[tokio::test]
    async fn test_storage_handler() {
        let hat = storage_hat();
        let input = HatInput {
            event: "observation.captured".to_string(),
            data: serde_json::json!({"observation_id": "123"}),
            correlation_id: None,
        };

        let output = hat.execute(input).await.unwrap();
        assert!(output.success);
        assert_eq!(output.events, vec!["data.committed"]);
    }

    #[tokio::test]
    async fn test_retrieval_handler() {
        let hat = retrieval_hat();
        let input = HatInput {
            event: "search.request".to_string(),
            data: serde_json::json!({"query": "test"}),
            correlation_id: None,
        };

        let output = hat.execute(input).await.unwrap();
        assert!(output.success);
        assert_eq!(output.events, vec!["search.results"]);
    }

    #[tokio::test]
    async fn test_injection_handler() {
        let hat = injection_hat();
        let input = HatInput {
            event: "search.results".to_string(),
            data: serde_json::json!({"results": []}),
            correlation_id: None,
        };

        let output = hat.execute(input).await.unwrap();
        assert!(output.success);
        assert_eq!(output.events, vec!["context.injected"]);
    }
}
