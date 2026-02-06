# Architecture Overview

This document provides a high-level architectural overview of Claude-Mem Rust.

## Table of Contents

- [System Architecture](#system-architecture)
- [Component Overview](#component-overview)
- [Data Flow](#data-flow)
- [Storage Architecture](#storage-architecture)
- [Hat System](#hat-system)
- [Search Architecture](#search-architecture)
- [Performance Characteristics](#performance-characteristics)

## System Architecture

Claude-Mem Rust follows a layered architecture with clear separation of concerns:

```
┌─────────────────────────────────────────────────────────────┐
│                     Client Layer                            │
│  • Claude Code (Node.js)                                    │
│  • Hook Scripts                                             │
│  • CLI Tools                                                │
└──────────────────────┬──────────────────────────────────────┘
                       │ FFI (napi-rs) / HTTP
                       ▼
┌─────────────────────────────────────────────────────────────┐
│                      API Layer                              │
│  • HTTP API (Axum)                                          │
│  • MCP Server                                               │
│  • CLI Interface                                            │
└──────────────────────┬──────────────────────────────────────┘
                       │
                       ▼
┌─────────────────────────────────────────────────────────────┐
│                    Hat System Layer                         │
│  • EventBus (Pub/Sub)                                       │
│  • HatRegistry                                              │
│  • 5 Core Hats:                                             │
│    - ObservationCaptureHat                                  │
│    - CompressionHat                                         │
│    - StorageHat                                             │
│    - RetrievalHat                                           │
│    - InjectionHat                                           │
└──────────────────────┬──────────────────────────────────────┘
                       │
                       ▼
┌─────────────────────────────────────────────────────────────┐
│                    Core Types Layer                         │
│  • Observation                                              │
│  • Summary                                                  │
│  • Session                                                  │
│  • Memory Types                                             │
└──────────────────────┬──────────────────────────────────────┘
                       │
                       ▼
┌─────────────────────────────────────────────────────────────┐
│                  Storage Engine Layer                       │
│  • Header (Metadata)                                        │
│  • WAL (Crash Safety)                                       │
│  • Frame Compression (Zstd)                                 │
│  • Lex Index (Tantivy)                                      │
│  • Vec Index (HNSW)                                         │
│  • Time Index                                              │
└──────────────────────┬──────────────────────────────────────┘
                       │
                       ▼
┌─────────────────────────────────────────────────────────────┐
│                  .cmem Single File                          │
│  • Embedded WAL                                             │
│  • Compressed Data Segments                                 │
│  • Embedded Indices                                         │
└─────────────────────────────────────────────────────────────┘
```

## Component Overview

### Workspace Crates

Claude-Mem Rust is organized as a Cargo workspace with the following crates:

#### claudemem-core
**Purpose:** Core types and traits

**Exports:**
- `Observation`: Event data structure
- `Summary`: AI-compressed knowledge
- `Session`: User session tracking
- `Event`: Event system primitives
- `MemoryType`: Pattern, Decision, Fix, Context

**Dependencies:** None (foundational crate)

#### claudemem-store
**Purpose:** Storage engine (Memvid-inspired)

**Exports:**
- `Header`: File header codec
- `Wal`: Write-Ahead Log
- `Frame`: Compression layer
- `SearchEngine`: Hybrid search
- `ClaudeMemStore`: Main store implementation

**Dependencies:**
- `claudemem-core`
- `tantivy`: Full-text search
- `hnsw`: Vector similarity
- `zstd`: Compression
- `bincode`: Serialization

#### claudemem-hats
**Purpose:** Orchestration system (Ralph-style)

**Exports:**
- `Hat`: Hat trait
- `HatRegistry`: Hat management
- `EventBus`: Pub/sub routing
- 5 core hat implementations

**Dependencies:**
- `claudemem-core`
- `claudemem-store`
- `tokio`: Async runtime

#### claudemem-api
**Purpose:** HTTP API (Axum)

**Exports:**
- `create_router`: API router
- `handlers`: Request handlers
- `middleware`: Logging, CORS

**Dependencies:**
- `claudemem-core`
- `claudemem-store`
- `claudemem-hats`
- `axum`: Web framework

#### claudemem-ffi
**Purpose:** Node.js bindings (napi-rs)

**Exports:**
- FFI functions for Node.js
- TypeScript type definitions

**Dependencies:**
- `claudemem-core`
- `claudemem-store`
- `napi`: FFI framework

#### claudemem-cli
**Purpose:** Command-line tools

**Exports:**
- `claudemem` CLI binary

**Dependencies:**
- All workspace crates

## Data Flow

### Write Path (Observation → Storage)

```
1. Claude Code calls FFI/Hook
   ↓
2. API Layer receives request
   ↓
3. ObservationCaptureHat captures event
   ↓
4. Publishes: observation.captured
   ↓
5. CompressionHat processes (async)
   ↓
6. Publishes: summary.created
   ↓
7. StorageHat writes to WAL
   ↓
8. Compresses with Frame (Zstd)
   ↓
9. Updates Lex Index (Tantivy)
   ↓
10. Updates Vec Index (HNSW)
    ↓
11. Flushes to .cmem file
```

### Read Path (Query → Results)

```
1. Search request via API/CLI
   ↓
2. RetrievalHat receives: search.request
   ↓
3. Parallel execution:
   ├─ Tantivy search (BM25)
   └─ HNSW search (Cosine)
   ↓
4. Reciprocal Rank Fusion (RRF)
   ↓
5. Publishes: search.results
   ↓
6. InjectionHat formats results
   ↓
7. Publishes: context.injected
   ↓
8. Returns to Claude Code
```

## Storage Architecture

### .cmem File Format

```
┌─────────────────────────────────────────┐
│ Header (4KB)                            │
│ • Magic: "CMEM"                         │
│ • Version: 1                            │
│ • Creation Time                         │
│ • Offsets to sections                   │
│ • Checksums                             │
├─────────────────────────────────────────┤
│ Embedded WAL (1-64MB)                   │
│ • Circular buffer                       │
│ • Crash-safe writes                     │
│ • Checkpoint markers                    │
├─────────────────────────────────────────┤
│ Data Segments (Compressed)              │
│ • Observations (Zstd level 3)           │
│ • Summaries (Zstd level 3)              │
│ • Sessions                              │
├─────────────────────────────────────────┤
│ Lex Index (Tantivy)                     │
│ • Inverted index                        │
│ • BM25 statistics                       │
│ • Document store                        │
├─────────────────────────────────────────┤
│ Vec Index (HNSW)                        │
│ • Proximity graph                       │
│ • Vector embeddings (384-dim)           │
│ • Connectivity: M=16                    │
├─────────────────────────────────────────┤
│ Time Index                              │
│ • Timestamp B-Tree                      │
│ • Range queries                         │
├─────────────────────────────────────────┤
│ TOC (Table of Contents)                │
│ • Observation count                     │
│ • Summary count                         │
│ • Session count                         │
│ • Free space map                        │
└─────────────────────────────────────────┘
```

### Write-Ahead Log (WAL)

**Purpose:** Ensure crash safety and atomicity

**Operation:**
1. All writes go to WAL first
2. WAL is circular (overwrites old data)
3. Checkpoints flush to main storage
4. Recovery replays WAL after crash

**Configuration:**
- Size: 1-64 MB (default: 64MB)
- Checkpoint: Every 300s or when WAL is 75% full
- Format: Append-only with checksums

### Compression Strategy

**Frame Compression (Zstd):**
- Level 3 (default): Balanced speed/ratio
- Achieves 2-3x compression on text
- Near-instant decompression

**AI Compression (Summaries):**
- Uses Claude API to compress observations
- 60-80% size reduction
- Maintains semantic fidelity

## Hat System

The Hat system provides event-driven orchestration inspired by Ralph.

### Event Bus

Pub/sub pattern for decoupled communication:

```rust
// Subscribe to events
event_bus.subscribe("observation.captured", |event| {
    // Handle observation
});

// Publish events
event_bus.publish("observation.captured", observation_data);
```

### Core Hats

#### 1. ObservationCaptureHat
**Subscribes:** `tool.use`, `user.message`, `assistant.message`
**Publishes:** `observation.captured`
**Responsibility:** Capture events with full context

#### 2. CompressionHat
**Subscribes:** `observation.captured`
**Publishes:** `summary.created`
**Responsibility:** AI compression using Claude SDK

#### 3. StorageHat
**Subscribes:** `observation.captured`, `summary.created`
**Publishes:** `data.committed`
**Responsibility:** Persist to .cmem with WAL

#### 4. RetrievalHat
**Subscribes:** `search.request`
**Publishes:** `search.results`
**Responsibility:** Hybrid search (Tantivy + HNSW)

#### 5. InjectionHat
**Subscribes:** `search.results`
**Publishes:** `context.injected`
**Responsibility:** Format for Claude Code injection

## Search Architecture

### Hybrid Search (RRF)

Combines three search strategies:

1. **Lexical Search (Tantivy BM25)**
   - Exact word matching
   - Phrase queries
   - Boost: 0.5 (default)

2. **Vector Search (HNSW)**
   - Semantic similarity
   - Cosine distance
   - Boost: 0.5 (default)

3. **Reciprocal Rank Fusion (RRF)**
   ```
   score(d) = Σ (1 / (k + rank_i(d)))
   ```
   - Combines rankings
   - k = 60 (default)

### HNSW Parameters

**M = 16**: Graph connectivity
- Higher: Better recall, slower search
- Lower: Faster search, lower recall

**ef_construction = 200**: Build-time accuracy
- Higher: Better index quality

**ef_search = 50**: Query-time accuracy
- Higher: Better results, slower

## Performance Characteristics

### Benchmarks (Target)

| Operation | TypeScript | Rust (Target) | Improvement |
|-----------|-----------|---------------|-------------|
| Cold Start | 2000ms | 50ms | **40x** |
| Warm Start | 500ms | 10ms | **50x** |
| Write | 2ms | 0.4ms | **5x** |
| Search | 200ms | 50ms | **4x** |
| Compression | 1000ms | 200ms | **5x** |

### Memory Usage

| Component | TypeScript | Rust (Target) | Improvement |
|-----------|-----------|---------------|-------------|
| Base | 80MB | 8MB | **10x** |
| Indices | 50MB | 10MB | **5x** |
| Cache | 20MB | 2MB | **10x** |
| **Total** | **150MB** | **20MB** | **7.5x** |

### Throughput

| Operation | TypeScript | Rust (Target) | Improvement |
|-----------|-----------|---------------|-------------|
| Writes (ops/s) | 500 | 5000 | **10x** |
| Searches (ops/s) | 100 | 1000 | **10x** |
| Concurrent Users | 10 | 100 | **10x** |

## Concurrency Model

### Async Runtime (Tokio)

- Multi-threaded scheduler
- Work-stealing for load balancing
- 4-8 worker threads (default)

### Locking Strategy

- **Reads**: Lock-free (RwLock read mode)
- **Writes**: Exclusive locks (RwLock write mode)
- **Index Updates**: Batch operations

### Thread Safety

All public types are `Send` and `Sync` where appropriate:

```rust
pub struct ClaudeMemStore {
    inner: Arc<RwLock<StoreInner>>,
}
```

## Error Handling

### Error Types

```rust
pub enum ClaudeMemError {
    Store(StoreError),
    Search(SearchError),
    Compression(CompressionError),
    Ffi(FfiError),
    Io(io::Error),
}
```

### Error Propagation

Uses `Result<T, ClaudeMemError>` throughout:

```rust
pub fn store_observation(
    &self,
    obs: Observation,
) -> Result<(), ClaudeMemError> {
    // ...
}
```

## Security Considerations

### Input Validation

- All user inputs validated
- Path traversal protection
- SQL injection not applicable (no SQL)

### API Security

- Optional API key authentication
- CORS configuration
- Rate limiting (future)

### Data Encryption

- At rest: Optional (via filesystem encryption)
- In transit: TLS for HTTP API
- Future: Field-level encryption

## Testing Strategy

### Unit Tests

- Per-module tests
- >80% coverage target
- Fast execution (<5s total)

### Integration Tests

- End-to-end workflows
- FFI integration
- API contracts

### Performance Tests

- Criterion benchmarks
- Regression detection
- Target validation

## Next Steps

- [API Documentation](api.md) - Detailed API reference
- [FFI Integration Guide](ffi.md) - Node.js integration
- [Code Organization](code-organization.md) - Module structure
