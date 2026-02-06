# Claude-Mem Rust Migration Plan

**Author**: Migration Planner Hat
**Date**: 2026-02-05
**Status**: Phase 0 Complete
**Objective**: Migrate claude-mem from TypeScript to Rust with 10-40x performance improvements

---

## Executive Summary

This plan details the migration of claude-mem (TypeScript) to Rust, leveraging Ralph's Hat system for orchestration and Memvid's storage engine design. The migration is structured in 10 phases, with an estimated completion time of 16-20 weeks.

**Key Goals:**
- **40x faster startup** (2s → 50ms)
- **10x higher throughput** (500 → 5000 ops/s)
- **4x faster search** (200ms → 50ms)
- **7.5x less memory** (150MB → 20MB)

**Critical Success Factors:**
- Zero-copy FFI bridge for performance
- Exact replication of hybrid search algorithm
- Safe data migration from SQLite to .cmem
- Backward compatibility with existing hook scripts

---

## TypeScript Codebase Analysis

### Architecture Overview

The TypeScript claude-mem consists of:

```
claude-mem/
├── src/
│   ├── services/
│   │   ├── worker/          # Business logic (~20 files)
│   │   │   ├── SessionManager.ts
│   │   │   ├── DatabaseManager.ts
│   │   │   ├── SDKAgent.ts  # AI compression
│   │   │   ├── GeminiAgent.ts
│   │   │   ├── SearchManager.ts  # Hybrid search
│   │   │   ├── SSEBroadcaster.ts
│   │   │   └── agents/      # Provider implementations
│   │   ├── sqlite/          # Storage layer (~20 files)
│   │   │   ├── SessionStore.ts
│   │   │   ├── observations/
│   │   │   ├── sessions/
│   │   │   ├── summaries/
│   │   │   └── migrations.ts
│   │   ├── sync/            # Chroma integration
│   │   │   └── ChromaSync.ts
│   │   ├── server/          # Express HTTP server
│   │   ├── infrastructure/  # Process management
│   │   └── integrations/    # Cursor hooks
│   ├── hooks/               # 5 lifecycle hooks
│   ├── sdk/                 # Claude SDK wrapper
│   └── cli/                 # Command-line tools
```

### Key Dependencies

| Package | Version | Purpose | Rust Equivalent |
|---------|---------|---------|-----------------|
| `@anthropic-ai/claude-agent-sdk` | ^0.1.76 | AI compression | reqwest + manual API calls |
| `@modelcontextprotocol/sdk` | ^1.25.1 | MCP integration | Custom MCP client |
| `express` | ^4.18.2 | HTTP server | Axum |
| `sqlite3` | bundled | Database | Custom .cmem format |
| `chroma-js` | (implicit) | Vector search | HNSW (in-process) |

### Data Flow

```
Claude Code (Hook Scripts)
    ↓
Worker Service (Express + SSE)
    ↓
SessionManager (track active session)
    ↓
DatabaseManager (SQLite persistence)
    ↓
SDKAgent (Anthropic API → summary)
    ↓
SearchManager (Chroma + SQLite)
    ↓
SSEBroadcaster (UI updates)
```

---

## Module Dependency Graph

### Bottom-Up Dependency Structure

```
LEVEL 1: Foundations (No dependencies)
└─ claudemem-core (types, traits)
   ├─ observation.rs
   ├─ summary.rs
   ├─ session.rs
   ├─ memory.rs
   └─ event.rs

└─ claudemem-store (storage engine)
   ├─ io/header.rs
   ├─ io/wal.rs
   ├─ frame.rs
   ├─ index/lex.rs (Tantivy)
   ├─ index/vec.rs (HNSW)
   ├─ search/hybrid.rs
   └─ memvid.rs

LEVEL 2: Orchestration (depends on Level 1)
└─ claudemem-hats (Hat system)
   ├─ hat.rs
   ├─ hat_registry.rs
   ├─ event_bus.rs
   └─ hats/
      ├─ capture.rs (ObservationCaptureHat)
      ├─ compression.rs (CompressionHat)
      ├─ storage.rs (StorageHat)
      ├─ retrieval.rs (RetrievalHat)
      └─ injection.rs (InjectionHat)

└─ claudemem-cli (migration tool)
   └─ migrate.rs

LEVEL 3: Interfaces (depends on Level 2)
└─ claudemem-api (HTTP server)
   ├─ routes/observations.rs
   ├─ routes/search.rs
   ├─ routes/sessions.rs
   └─ middleware/

└─ claudemem-ffi (Node.js bridge)
   └─ lib.rs

LEVEL 4: Integration
└─ Integration Tests
```

### Critical Path Analysis

**Critical Path to MVP:**
1. claudemem-core (1 week) ✅ DONE
2. claudemem-store (3 weeks) ← **CURRENT BLOCKER**
3. claudemem-hats (3 weeks)
4. claudemem-ffi (2 weeks)
5. Integration & Testing (2 weeks)

**Parallel Opportunities:**
- claudemem-cli can parallel with claudemem-hats
- claudemem-api can parallel with claudemem-ffi

---

## Migration Phases (0-9)

### Phase 0: Analysis and Planning ✅ COMPLETE
**Duration**: 1 day (2026-02-05)
**Status**: Complete

**Completed:**
- ✅ Deep analysis of Ralph codebase
- ✅ Deep analysis of Memvid storage engine
- ✅ Deep analysis of Claude-Mem TypeScript
- ✅ Architecture design documented
- ✅ Migration strategy defined
- ✅ Ralph Hat configuration created

**Deliverables:**
- This document
- `risk_assessment.md`
- `test_strategy.md`
- `claudemem-migration.yml`

---

### Phase 1: Core Infrastructure ✅ COMPLETE
**Duration**: 1 day (2026-02-05)
**Status**: Complete

**Completed:**
- ✅ Cargo workspace structure
- ✅ Core types (observation, summary, session, memory, event)
- ✅ Workspace dependencies
- ✅ README and documentation
- ✅ 22 unit tests passing

**Files Created:**
```
claudemem-core/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── observation.rs
    ├── summary.rs
    ├── session.rs
    ├── memory.rs
    └── event.rs
```

---

### Phase 2: Storage Layer 🚧 NEXT
**Duration**: 2-3 weeks
**Target**: 2026-02-26
**Status**: Not Started
**Dependencies**: Phase 1

**Tasks:**

#### 2.1 Crate Structure
- [ ] Create `claudemem-store/Cargo.toml`
- [ ] Add Tantivy and HNSW dependencies
- [ ] Create module structure

#### 2.2 Header Codec (`src/io/header.rs`)
- [ ] 4KB fixed-size header structure
- [ ] Magic number validation ("CMEM")
- [ ] Version checking (semver)
- [ ] BLAKE3 checksums
- [ ] Offset and size fields (header, wal, data, indices, toc)
- [ ] Header serialization/deserialization
- [ ] Unit tests (>80% coverage)

**Rust Types:**
```rust
pub struct Header {
    pub magic: [u8; 4],           // "CMEM"
    pub version: Version,
    pub header_checksum: [u8; 32],
    pub header_size: u64,
    pub wal_offset: u64,
    pub wal_size: u64,
    pub data_offset: u64,
    pub data_size: u64,
    pub lex_offset: u64,
    pub lex_size: u64,
    pub vec_offset: u64,
    pub vec_size: u64,
    pub time_offset: u64,
    pub time_size: u64,
    pub toc_offset: u64,
    pub toc_size: u64,
    pub created_at: DateTime<Utc>,
    pub last_modified: DateTime<Utc>,
}
```

#### 2.3 Write-Ahead Log (`src/io/wal.rs`)
- [ ] Circular buffer (1-64MB configurable)
- [ ] Append-only writes with sequence numbers
- [ ] Checkpoint on threshold (75% capacity)
- [ ] Crash recovery (replay on startup)
- [ ] Flush operations (fsync)
- [ ] Unit tests (>80% coverage)

**Key Operations:**
```rust
impl Wal {
    pub fn append(&mut self, entry: WalEntry) -> Result<Sequence>;
    pub fn checkpoint(&mut self) -> Result<()>;
    pub fn replay(&self) -> Result<Vec<WalEntry>>;
    pub fn flush(&mut self) -> Result<()>;
}
```

#### 2.4 Frame Compression (`src/frame.rs`)
- [ ] Immutable frame structure
- [ ] BLAKE3 checksum calculation
- [ ] Zstd compression (level 3 default)
- [ ] Metadata and tags support
- [ ] BlobReader for streaming large frames
- [ ] Unit tests (>80% coverage)

**Rust Types:**
```rust
pub struct Frame {
    pub id: FrameId,
    pub frame_type: FrameType,
    pub checksum: [u8; 32],
    pub compressed_size: usize,
    pub uncompressed_size: usize,
    pub metadata: HashMap<String, String>,
    pub tags: Vec<String>,
    pub data: Vec<u8>,  // Zstd compressed
}
```

#### 2.5 Tantivy Integration (`src/index/lex.rs`)
- [ ] Index schema definition
- [ ] Index building from observations
- [ ] BM25 query handling
- [ ] Index updates (add/delete)
- [ ] Multi-field search (content, tags, metadata)
- [ ] Unit tests (>80% coverage)

**Index Schema:**
```rust
pub struct LexSchema {
    pub id: Field,        // Stored, indexed
    pub content: Field,   // Text, tokenized
    pub tags: Field,      // Text, tokenized
    pub timestamp: Field, // Integer, indexed
    pub session_id: Field, // Facet
}
```

#### 2.6 HNSW Integration (`src/index/vec.rs`)
- [ ] HNSW index structure
- [ ] Index building from embeddings
- [ ] Nearest neighbor search (Cosine similarity)
- [ ] Index updates (add/delete)
- [ ] Tunable parameters (M, ef_construction)
- [ ] Unit tests (>80% coverage)

**Configuration:**
```rust
pub struct HnswConfig {
    pub dim: usize,              // 1536 for OpenAI embeddings
    pub m: usize,                // 16 (default)
    pub ef_construction: usize,  // 200 (default)
    pub ef_search: usize,        // 50 (default)
}
```

#### 2.7 Hybrid Search (`src/search/hybrid.rs`)
- [ ] Reciprocal Rank Fusion (RRF) algorithm
- [ ] Alpha weighting (text vs vector)
- [ ] Top-K selection (K=10 default)
- [ ] Score normalization
- [ ] Unit tests (>80% coverage)

**RRF Algorithm:**
```rust
pub fn reciprocal_rank_fusion(
    lex_results: Vec<LexResult>,
    vec_results: Vec<VecResult>,
    k: usize,
    alpha: f32,  // 0.5 = equal weight
) -> Vec<SearchResult> {
    // RRF(k) = 1/(k + rank)
    // Combined score = alpha * lex_score + (1 - alpha) * vec_score
}
```

#### 2.8 MemvidStore (`src/memvid.rs`)
- [ ] File lifecycle management (create, open, close)
- [ ] CRUD operations (create, read, update, delete)
- [ ] Transaction support (batch operations)
- [ ] Lock management (file locks)
- [ ] Auto-checkpoint on threshold
- [ ] Integration tests

**Key Operations:**
```rust
impl ClaudeMemStore {
    pub fn create(path: &Path) -> Result<Self>;
    pub fn open(path: &Path) -> Result<Self>;
    pub fn close(&mut self) -> Result<()>;

    pub fn create_observation(&mut self, obs: Observation) -> Result<()>;
    pub fn get_observation(&self, id: &str) -> Result<Option<Observation>>;
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<Observation>>;
    pub fn timeline(&self, session_id: &str, start: DateTime, end: DateTime)
        -> Result<Vec<Observation>>;
}
```

**Acceptance Criteria:**
- All unit tests pass (>80% coverage)
- Integration tests pass (10K observations)
- Crash recovery works (kill process during write)
- Search accuracy matches TypeScript (within 5%)
- Performance benchmarks meet targets

---

### Phase 3: Hat System
**Duration**: 3-4 weeks
**Target Start**: 2026-02-26
**Target End**: 2026-03-26
**Dependencies**: Phase 2

**Tasks:**

#### 3.1 Hat Type (`src/hat.rs`)
- [ ] Hat structure (from Ralph)
- [ ] HatId, name, description
- [ ] Subscriptions (Vec<Topic>)
- [ ] Publishes (Vec<Topic>)
- [ ] Instructions (Markdown)
- [ ] Unit tests

**Rust Types:**
```rust
pub struct Hat {
    pub id: HatId,
    pub name: String,
    pub description: String,
    pub subscriptions: Vec<Topic>,
    pub publishes: Vec<Topic>,
    pub instructions: String,
}

pub struct Topic {
    pub pattern: String,  // "observation.captured", "*.error"
}
```

#### 3.2 HatRegistry (`src/hat_registry.rs`)
- [ ] Register and manage hats
- [ ] Topic-based subscription matching
- [ ] Prefix index for O(1) lookups
- [ ] Wildcard support ("*", "*.error")
- [ ] Unit tests

**Key Operations:**
```rust
impl HatRegistry {
    pub fn register(&mut self, hat: Hat) -> Result<()>;
    pub fn subscribers(&self, event: &Event) -> Vec<HatId>;
    pub fn get_hat(&self, id: &HatId) -> Option<&Hat>;
}
```

#### 3.3 EventBus (`src/event_bus.rs`)
- [ ] Publish events to subscribers
- [ ] Topic pattern matching
- [ ] Event chaining (A → B → C)
- [ ] Error handling and recovery
- [ ] Async execution
- [ ] Unit tests

**Key Operations:**
```rust
impl EventBus {
    pub async fn publish(&mut self, event: Event) -> Result<Vec<EventResult>>;
    pub fn subscribe<F>(&mut self, topic: Topic, handler: F) -> SubscriptionId;
    pub async fn run(&mut self) -> Result<()>;
}
```

#### 3.4 Five Core Hats

##### ObservationCaptureHat
- [ ] Subscribe: `tool.use`, `user.message`, `assistant.message`
- [ ] Publish: `observation.captured`
- [ ] Capture events with full context
- [ ] Timestamp generation
- [ ] Metadata extraction
- [ ] Unit tests

##### CompressionHat
- [ ] Subscribe: `observation.captured`
- [ ] Publish: `summary.created`
- [ ] Claude SDK integration (HTTP)
- [ ] Compression prompt templates
- [ ] Summary parsing
- [ ] Error handling
- [ ] Unit tests

##### StorageHat
- [ ] Subscribe: `observation.captured`, `summary.created`
- [ ] Publish: `data.committed`
- [ ] Persist to MemvidStore
- [ ] WAL operations
- [ ] Checkpoint management
- [ ] Unit tests

##### RetrievalHat
- [ ] Subscribe: `search.request`
- [ ] Publish: `search.results`
- [ ] Hybrid search execution
- [ ] Query parsing
- [ ] Result ranking
- [ ] Unit tests

##### InjectionHat
- [ ] Subscribe: `search.results`
- [ ] Publish: `context.injected`
- [ ] Format for Claude Code injection
- [ ] Progressive disclosure (token budgeting)
- [ ] Markdown formatting
- [ ] Unit tests

#### 3.5 Hat Orchestration
- [ ] Hat lifecycle (start, stop, error)
- [ ] Event ordering guarantees
- [ ] Error propagation
- [ ] Shutdown coordination
- [ ] Integration tests

**Acceptance Criteria:**
- All unit tests pass (>80% coverage)
- End-to-end event flow works
- Multiple hats handle same event correctly
- Error handling prevents cascading failures
- Performance benchmarks meet targets

---

### Phase 4: FFI Bridge
**Duration**: 2 weeks
**Target Start**: 2026-03-26
**Target End**: 2026-04-09
**Dependencies**: Phase 3

**Tasks:**

#### 4.1 napi-rs Setup
- [ ] Create `claudemem-ffi/Cargo.toml`
- [ ] Configure napi-rs with async features
- [ ] Setup build scripts for all platforms
- [ ] TypeScript generation configuration

#### 4.2 FFI Functions

##### Daemon Lifecycle
- [ ] `start_daemon(config: String) -> Promise<void>`
- [ ] `stop_daemon() -> Promise<void>`
- [ ] `health_check() -> HealthStatus`

##### Observation Capture
- [ ] `capture_observation(...) -> Promise<string>` (returns obs_id)

##### Search
- [ ] `search_memories(...) -> Promise<SearchResult[]>`

##### Timeline
- [ ] `get_timeline(...) -> Promise<TimelineEntry[]>`

##### Session Management
- [ ] `create_session(...) -> Promise<string>` (returns session_id)
- [ ] `close_session(...) -> Promise<void>`

#### 4.3 Type Mapping
- [ ] Rust types → TypeScript definitions
- [ ] Error handling (Result<T, E> → Promise<T>)
- [ ] Date/DateTime handling
- [ ] Zero-copy for large data structures

#### 4.4 Testing
- [ ] Unit tests for each FFI function
- [ ] Integration tests with Node.js
- [ ] Memory leak tests
- [ ] Performance benchmarks

**Acceptance Criteria:**
- All unit tests pass
- Integration tests with real Node.js
- Memory leak-free (24-hour test)
- Performance overhead <10%

---

### Phase 5: HTTP API
**Duration**: 2 weeks
**Target Start**: 2026-04-09
**Target End**: 2026-04-23
**Dependencies**: Phase 3
**Can parallel with**: Phase 4

**Tasks:**

#### 5.1 Axum Setup
- [ ] Create `claudemem-api/Cargo.toml`
- [ ] Configure Axum with tokio
- [ ] Setup middleware (logging, error handling)
- [ ] CORS configuration

#### 5.2 API Endpoints

##### Observations
- [ ] `POST /api/observations` - Create observation
- [ ] `GET /api/observations/:id` - Get observation
- [ ] `GET /api/observations?session_id=:id` - List observations

##### Search
- [ ] `POST /api/search` - Search memories
- [ ] `GET /api/search/suggest?query=:q` - Query suggestions

##### Timeline
- [ ] `GET /api/timeline/:session_id` - Get timeline
- [ ] `GET /api/timeline/:session_id?start=:ts&end=:ts` - Time range

##### Sessions
- [ ] `POST /api/sessions` - Create session
- [ ] `GET /api/sessions/:id` - Get session
- [ ] `DELETE /api/sessions/:id` - Close session

##### Health
- [ ] `GET /health` - Health check
- [ ] `GET /metrics` - Prometheus metrics

#### 5.3 Documentation
- [ ] OpenAPI 3.0 specification
- [ ] Request/response examples
- [ ] Error documentation

**Acceptance Criteria:**
- All endpoints functional
- OpenAPI spec complete
- Integration tests pass
- Load tests pass (100 concurrent connections)

---

### Phase 6: Data Migration
**Duration**: 3-4 weeks
**Target Start**: 2026-04-23
**Target End**: 2026-05-21
**Dependencies**: Phase 4 OR 5 (need at least one interface)

**Tasks:**

#### 6.1 SQLite Reader
- [ ] Connect to existing SQLite database
- [ ] Read observations table
- [ ] Read sessions table
- [ ] Read summaries table
- [ ] Read prompts table

#### 6.2 Schema Mapping
- [ ] Map SQLite → Rust types
- [ ] Handle type conversions
- [ ] Handle missing fields
- [ ] Validate data integrity

#### 6.3 Batch Processing
- [ ] Process in batches of 1000 records
- [ ] Progress reporting
- [ ] Checkpoint after each batch
- [ ] Resume capability

#### 6.4 Validation
- [ ] Record count validation
- [ ] Random sampling for accuracy
- [ ] BLAKE3 checksums
- [ ] Search result comparison

#### 6.5 Rollback
- [ ] Keep SQLite as backup
- [ ] Migration log
- [ ] Rollback procedure
- [ ] 30-day grace period

#### 6.6 Special Cases
- [ ] Regenerate embeddings (if needed)
- [ ] Handle pending messages
- [ ] Rebuild timeline from timestamps

**Acceptance Criteria:**
- All data migrated without loss
- Validation checks pass
- Rollback tested
- Performance tested on 10K+ observations

---

### Phase 7: Testing
**Duration**: 2 weeks
**Target Start**: 2026-05-21
**Target End**: 2026-06-04
**Dependencies**: Phase 6

**Tasks:**

#### 7.1 Unit Tests
- [ ] Ensure >80% coverage across all crates
- [ ] Use `cargo-tarpaulin` for coverage reporting

#### 7.2 Integration Tests
- [ ] End-to-end workflow tests
- [ ] Hook script integration
- [ ] MCP server functionality
- [ ] Real Claude Code workflows

#### 7.3 Performance Benchmarks
- [ ] Startup time (<100ms target)
- [ ] Memory usage (<50MB target)
- [ ] Write throughput (>1000 ops/s target)
- [ ] Search latency (<100ms target)
- [ ] Use `criterion` for benchmarking

#### 7.4 Compatibility Tests
- [ ] Side-by-side with TypeScript
- [ ] Same inputs → same outputs
- [ ] API compatibility
- [ ] Hook script compatibility

**Acceptance Criteria:**
- >80% test coverage
- All benchmarks meet targets
- Compatibility verified

---

### Phase 8: Documentation
**Duration**: 2 weeks
**Target Start**: 2026-06-04
**Target End**: 2026-06-18
**Dependencies**: Phase 7

**Tasks:**

#### 8.1 User Documentation
- [ ] Installation guide
- [ ] Quick start tutorial
- [ ] Configuration reference
- [ ] Troubleshooting guide
- [ ] FAQ

#### 8.2 Developer Documentation
- [ ] Architecture overview
- [ ] API documentation (rustdoc)
- [ ] Contributing guide
- [ ] Code organization

#### 8.3 Migration Guide
- [ ] Migration steps
- [ ] Rollback procedure
- [ ] Data validation
- [ ] Common issues

#### 8.4 Rustdoc Generation
- [ ] Document all public APIs
- [ ] Include examples
- [ ] Generate docs with `cargo doc`

**Acceptance Criteria:**
- All documentation complete
- rustdoc builds without warnings
- User guide tested by external users

---

### Phase 9: Release
**Duration**: 1 week
**Target Start**: 2026-06-18
**Target End**: 2026-06-25
**Dependencies**: Phase 8

**Tasks:**

#### 9.1 Preparation
- [ ] Version bump (semantic versioning)
- [ ] Update CHANGELOG.md
- [ ] Update README.md
- [ ] Create release notes

#### 9.2 Build
- [ ] Build for all platforms:
  - macOS (aarch64, x86_64)
  - Linux (x86_64, aarch64)
  - Windows (x86_64)
- [ ] Test all binaries

#### 9.3 Security
- [ ] Security audit (`cargo audit`)
- [ ] Dependency audit
- [ ] Fix any vulnerabilities

#### 9.4 Publish
- [ ] Publish to crates.io
- [ ] Create GitHub release
- [ ] Update npm package (FFI bindings)
- [ ] Announce release (blog, discord, etc.)

**Acceptance Criteria:**
- All platforms build successfully
- Security audit passes
- Published and available

---

## Timeline and Milestones

### Gantt Chart

```
Phase 0: Analysis          [✓] Feb 5
Phase 1: Core Infra        [✓] Feb 5
Phase 2: Storage           [▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓] Feb 5-26
Phase 3: Hat System        [░░░░░░░░░░░░░░░░░░░░] Feb 26-Mar 26
Phase 4: FFI Bridge        [░░░░░░░░░░░░░░░] Mar 26-Apr 9
Phase 5: HTTP API          [░░░░░░░░░░░░░░░] Apr 9-23 (|| Phase 4)
Phase 6: Data Migration    [░░░░░░░░░░░░░░░░░░░] Apr 23-May 21
Phase 7: Testing           [░░░░░░░░░░░░░░░] May 21-Jun 4
Phase 8: Documentation     [░░░░░░░░░░░░░░░] Jun 4-18
Phase 9: Release           [░░░░░░░] Jun 18-25

Legend: ✓ = Complete, ▓ = In Progress, ░ = Planned
```

### Key Milestones

| Milestone | Date | Deliverable |
|-----------|------|-------------|
| M1 | Feb 5 | Phase 0-1 Complete |
| M2 | Feb 26 | Storage Layer Working |
| M3 | Mar 26 | Hat System Operational |
| M4 | Apr 9 | FFI Bridge Functional |
| M5 | Apr 23 | HTTP API Live |
| M6 | May 21 | Data Migration Complete |
| M7 | Jun 4 | Testing & Validation Complete |
| M8 | Jun 18 | Documentation Complete |
| M9 | Jun 25 | Release v1.0.0 |

---

## Resource Requirements

### Development Tools

- Rust 1.75+
- Node.js 20+ (for FFI)
- Ralph CLI (for orchestration)
- Git (version control)

### Dependencies

**Rust Crates:**
- tokio (async runtime)
- serde (serialization)
- tantivy (full-text search)
- hnsw_rs (vector search)
- napi (FFI)
- axum (HTTP server)

**External Services:**
- Anthropic API (for AI compression)
- (Optional) OpenAI API (for embeddings)

### Human Resources

- 1x Rust developer (full-time)
- 1x Testing engineer (part-time, Phase 7)
- 1x Technical writer (part-time, Phase 8)

### Estimated Effort

| Phase | Developer Hours | Testing Hours | Total |
|-------|----------------|---------------|-------|
| Phase 0 | 8 | 0 | 8 |
| Phase 1 | 8 | 4 | 12 |
| Phase 2 | 120 | 40 | 160 |
| Phase 3 | 160 | 60 | 220 |
| Phase 4 | 80 | 40 | 120 |
| Phase 5 | 80 | 40 | 120 |
| Phase 6 | 120 | 60 | 180 |
| Phase 7 | 40 | 80 | 120 |
| Phase 8 | 40 | 20 | 60 |
| Phase 9 | 16 | 8 | 24 |
| **Total** | **672** | **352** | **1024** |

**Total Timeline**: ~16-20 weeks (4-5 months)

---

## Next Steps

1. **Immediate (This Week)**:
   - ✅ Complete Phase 0 (Analysis)
   - ✅ Complete Phase 1 (Core Infrastructure)
   - ⏭️ Start Phase 2 (Storage Layer)

2. **Short-term (Next 2 Weeks)**:
   - Implement Header codec
   - Implement WAL basics
   - Setup Tantivy integration

3. **Medium-term (Next Month)**:
   - Complete Phase 2
   - Start Phase 3 (Hat System)

---

**Document Version**: 1.0
**Last Updated**: 2026-02-05
**Status**: Ready for Implementation
