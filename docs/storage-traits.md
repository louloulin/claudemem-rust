# Storage Trait Design

## Overview

This document describes the storage trait abstractions implemented in `claudemem-core/src/storage/`.

## Architecture

The storage layer is organized into several traits, each with a specific responsibility:

### Core Traits

#### `ObservationStore`
CRUD operations for observations:
- `store_observation()` - Store an observation
- `get_observation()` - Retrieve by ID
- `list_observations_by_session()` - List all observations for a session
- `delete_observation()` - Delete an observation
- `count_observations()` - Count observations for a session

#### `SessionStore`
CRUD operations for sessions:
- `store_session()` - Store a new session
- `get_session()` - Retrieve by ID
- `update_session()` - Update an existing session
- `list_sessions_by_project()` - List all sessions for a project
- `list_active_sessions()` - List all active sessions
- `delete_session()` - Delete a session
- `get_latest_session()` - Get the most recent session for a project

#### `SummaryStore`
CRUD operations for summaries:
- `store_summary()` - Store a new summary
- `get_summary()` - Retrieve by ID
- `list_summaries_by_session()` - List all summaries for a session
- `delete_summary()` - Delete a summary
- `get_latest_summary()` - Get the latest summary for a session

### Query Traits

#### `TimelineQuery`
Time-based queries for observations:
- `get_timeline()` - Get all observations for a session in chronological order
- `get_timeline_range()` - Get observations within a time range
- `get_recent_observations()` - Get recent observations across all sessions
- `get_observations_after()` - Get observations after a specific timestamp

#### `SearchBackend`
Search capabilities:
- `search_text()` - Full-text search using Tantivy (BM25)
- `search_vector()` - Vector similarity search using HNSW
- `search_hybrid()` - Hybrid search combining text and vector with Reciprocal Rank Fusion (RRF)

### Combined Trait

#### `Storage`
A convenience trait that combines all storage traits:
```rust
pub trait Storage:
    ObservationStore + SessionStore + SummaryStore +
    TimelineQuery + SearchBackend
{
}
```

Any type implementing all required traits automatically implements `Storage`.

## Error Handling

All storage operations return `StorageResult<T>` which is `Result<T, StorageError>`.

### `StorageError` Variants

- `Io` - I/O errors (file not found, permission denied, etc.)
- `Serialization` - Serialization/deserialization errors
- `NotFound` - Item not found
- `InvalidData` - Invalid data format
- `Database` - Database errors (for SQLite backend)
- `Search` - Search index errors
- `Transaction` - Transaction errors
- `Conflict` - Concurrent modification errors
- `Other` - Generic errors

## Design Principles

### 1. Async-First
All traits use `async fn` to support both synchronous (in-memory) and asynchronous (file, database) storage.

### 2. Backend Agnostic
Traits don't specify implementation details, allowing multiple backends:
- `.cmem` files (Memvid-based)
- SQLite
- In-memory (for testing)
- Future: PostgreSQL, Redis, etc.

### 3. Testing Friendly
Easy to create mock implementations:
```rust
struct MockObservationStore {
    observations: HashMap<String, Observation>,
}

#[async_trait]
impl ObservationStore for MockObservationStore {
    async fn store_observation(&mut self, obs: Observation) -> StorageResult<()> {
        self.observations.insert(obs.id.clone(), obs);
        Ok(())
    }
    // ... implement other methods
}
```

### 4. Separation of Concerns
Each trait has a single responsibility:
- **Store traits** - CRUD operations
- **Query traits** - Time-based and search queries
- **Search trait** - Search indexing and retrieval

## Implementation Status

### Completed
- ✅ Core trait definitions
- ✅ Error types
- ✅ Documentation
- ✅ Export from `claudemem-core`

### In Progress
- ⏳ `MemStore` implementation in `claudemem-store`
- ⏳ Migration system
- ⏳ Timeline queries
- ⏳ Search backend integration

### Planned
- 📋 In-memory store for testing
- 📋 SQLite backend
- 📋 Performance benchmarks

## Usage Example

```rust
use claudemem_core::{
    Storage, Observation, Session, Summary,
    ObservationStore, SessionStore, SummaryStore
};

async fn example(store: &mut impl Storage) -> Result<(), Box<dyn std::error::Error>> {
    // Create and store a session
    let session = Session::new("my-project".to_string(), "Build a feature".to_string());
    store.store_session(session).await?;

    // Create and store an observation
    let obs = Observation::new(
        session.id.clone(),
        ObservationType::ToolUse,
        "Read file".to_string(),
    );
    store.store_observation(obs).await?;

    // Query timeline
    let timeline = store.get_timeline(&session.id).await?;
    println!("Timeline: {} observations", timeline.len());

    // Search
    let results = store.search_text("file", 10).await?;
    println!("Found {} results", results.len());

    Ok(())
}
```

## Next Steps

1. Implement traits for `MemStore` in `claudemem-store`
2. Create migration system to transfer data between backends
3. Add comprehensive integration tests
4. Performance benchmarks comparing different backends
