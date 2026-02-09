# Architecture Analysis

**ClaudeMem Rust** - High-performance memory system for Claude Code

## Overview

ClaudeMem Rust is a modular, high-performance implementation of Claude's memory system, built as a Cargo workspace with 10 specialized crates. The architecture prioritizes type safety, memory safety, and performance while maintaining full compatibility with the TypeScript version's feature set.

**Key Achievement**: 10x faster startup, 8x less memory usage, 94% smaller binary compared to TypeScript.

## System Architecture

```
┌─────────────────────────────────────────────────────────┐
│                    Claude Code (Node.js)                │
│                  • Hook Scripts → Plugin System         │
└──────────────────────┬──────────────────────────────────┘
                       │ MCP / stdio
                       ▼
┌─────────────────────────────────────────────────────────┐
│                   ClaudeMem Rust                        │
│  ┌──────────────────────────────────────────────────┐  │
│  │  Entry Points                                   │  │
│  │  • MCP Server (stdio)      • CLI Tool           │  │
│  │  • HTTP API (:37777)       • Daemon             │  │
│  └──────────────────┬───────────────────────────────┘  │
│                     │                                   │
│  ┌──────────────────▼───────────────────────────────┐  │
│  │  Core Layer (claudemem-core)                     │  │
│  │  • Observations  • Summaries  • Sessions         │  │
│  │  • Events       • Adapters   • Storage Traits   │  │
│  └──────────────────┬───────────────────────────────┘  │
│                     │                                   │
│  ┌──────────────────▼───────────────────────────────┐  │
│  │  Storage Engine (claudemem-store)                │  │
│  │  • .cmem Single-File Format                      │  │
│  │  • Write-Ahead Log (WAL)                         │  │
│  │  • Hybrid Search (Tantivy + HNSW)                │  │
│  │  • Migration System                              │  │
│  └──────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────┘
```

## Workspace Structure

The project is organized as a Cargo workspace with clear separation of concerns:

```
claudemem-rust/
├── Cargo.toml                    # Workspace configuration
├── claudemem-core/               # Core types and traits (FOUNDATION)
├── claudemem-store/              # Storage engine (PERSISTENCE)
├── claudemem-context/            # Context building (LOGIC)
├── claudemem-hats/               # Hat system (ORCHESTRATION)
├── claudemem-api/                # HTTP REST API (INTERFACE)
├── claudemem-mcp/                # MCP server (INTERFACE)
├── claudemem-daemon/             # Background daemon (OPERATIONS)
├── claudemem-cli/                # CLI tool (INTERFACE)
├── claudemem-plugin/             # Claude Code plugin (INTEGRATION)
├── claudemem-ffi/                # Node.js FFI bindings (BRIDGE)
└── .claude-plugin/               # Plugin manifest and hooks
```

## Component Breakdown

### 1. claudemem-core (Foundation Layer)

**Purpose**: Core data structures, traits, and business logic

**Key Modules**:
- `memory.rs` - Memory types (Pattern, Decision, Fix, Context)
- `observation.rs` - Observation data structure
- `session.rs` - Session management
- `summary.rs` - AI-generated summaries
- `event.rs` - Event system for internal messaging
- `adapters/` - Input adapters (Cursor, RawInput, ClaudeCode)
- `handlers/` - Business logic handlers
- `hooks/` - Hook system for extensibility
- `parsers/` - Transcript parsing
- `storage/` - Storage traits and interfaces

**Dependencies**: None (foundational crate)

**Exports**:
```rust
pub use memory::{Memory, MemoryType};
pub use observation::{Observation, ObservationId, ObservationType};
pub use session::{Session, SessionId};
pub use summary::{Summary, SummaryId};
pub use storage::{Storage, ObservationStore, SessionStore, SummaryStore};
pub use event::{Event, EventBus, Topic};
```

### 2. claudemem-store (Persistence Layer)

**Purpose**: High-performance storage engine inspired by Memvid

**Key Features**:
- **Single-File Format** (.cmem) - All data in one file
- **Write-Ahead Log (WAL)** - Crash-safe transactions
- **Hybrid Search** - Tantivy (BM25) + HNSW (vector) + RRF ranking
- **Compression** - Zstandard for optimal compression ratio
- **Migration System** - Schema evolution support

**Key Modules**:
- `store.rs` - Main MemStore implementation
- `header.rs` - File header codec (bincode + zstd)
- `wal.rs` - Write-Ahead Log implementation
- `frame.rs` - Frame compression/decompression
- `search.rs` - Hybrid search engine
- `migration.rs` - Schema migration system
- `observations/` - Observation storage
- `sessions/` - Session storage
- `summaries/` - Summary storage
- `timeline.rs` - Timeline queries
- `session_manager.rs` - Active session management
- `session_recovery.rs` - Crash recovery system

**Storage Format**:
```
┌─────────────────────────────────────────┐
│ Header (4KB)                            │
│ • Magic: "CMEM"  • Version  • Offsets   │
├─────────────────────────────────────────┤
│ WAL (1-64MB, circular)                  │
│ • Transaction log  • Crash recovery     │
├─────────────────────────────────────────┤
│ Data Segments                           │
│ • Observations (Zstd compressed)        │
│ • Summaries (Zstd compressed)           │
│ • Sessions                              │
├─────────────────────────────────────────┤
│ Lex Index (Tantivy)                     │
│ • Full-text search (BM25)               │
├─────────────────────────────────────────┤
│ Vec Index (HNSW)                        │
│ • Vector similarity (Cosine)            │
├─────────────────────────────────────────┤
│ Time Index                              │
│ • Timeline queries (B-tree)             │
├─────────────────────────────────────────┤
│ TOC (Table of Contents)                 │
└─────────────────────────────────────────┘
```

**Dependencies**:
- `claudemem-core` - Core types
- `tantivy` - Full-text search
- `hnsw_rs` - Vector search
- `zstd` - Compression
- `bincode` - Serialization
- `blake3` - Checksums

### 3. claudemem-mcp (MCP Server)

**Purpose**: Model Context Protocol server for Claude Code integration

**Implementation**:
- **Protocol**: JSON-RPC 2.0 over stdio
- **Protocol Version**: 2025-03-26
- **Transport**: Standard input/output (JSON lines)

**Tools API (4 tools)**:
1. `__IMPORTANT` - Mark important observations
2. `search` - Hybrid search (keyword + semantic + temporal)
3. `timeline` - Timeline queries by session/time
4. `get_observations` - Retrieve observation details

**Resources API (2 resources)**:
1. `sessions:///` - Session listing and access
2. `summaries:///` - Summary listing and access

**Prompts API (4 templates)**:
1. `summarize` - Generate session summary
2. `search-help` - Search assistance
3. `session-context` - Session context injection
4. `code-analysis` - Code analysis prompts

**Key Modules**:
- `server.rs` - Main MCP server implementation
- `tools.rs` - Tool handlers
- `resources.rs` - Resource handlers
- `prompts.rs` - Prompt templates

**Dependencies**:
- `claudemem-core` - Core types
- `claudemem-store` - Storage backend
- `async-trait` - Async support

### 4. claudemem-daemon (Background Process)

**Purpose**: Long-running daemon for HTTP API and background tasks

**Features**:
- **HTTP Server** - REST API on configurable port (default: 37777)
- **Process Management** - PID file management
- **Signal Handling** - Graceful shutdown (SIGTERM, SIGINT)
- **Health Checks** - Periodic health monitoring
- **Log Rotation** - Automatic log file rotation
- **Configuration** - YAML/TOML config file support

**Key Modules**:
- `daemon.rs` - Main daemon implementation
- `config.rs` - Configuration file loading
- `health.rs` - Health check system
- `pidfile.rs` - PID file management
- `signal.rs` - Signal handling (SIGTERM, SIGINT, SIGHUP)
- `http.rs` - HTTP server (Axum-based)

**Configuration Example**:
```yaml
daemon:
  port: 37777
  host: "127.0.0.1"

logging:
  level: "info"
  format: "json"
  rotation: "daily"
  directory: "/var/log/claudemem"

api:
  cors_enabled: true
  max_request_size: "10MB"
```

**Dependencies**:
- `claudemem-store` - Storage backend
- `claudemem-api` - HTTP routes
- `axum` - HTTP framework
- `tokio` - Async runtime
- `tracing` - Logging
- `serde_yaml` / `toml` - Config parsing

### 5. claudemem-cli (Command-Line Interface)

**Purpose**: User-facing CLI for store management and queries

**Commands**:
- `init` - Initialize new store
- `serve` - Start HTTP API server
- `query` - Search memories
- `import` - Import from TypeScript SQLite
- `export` - Export to JSON
- `daemon-start` - Start background daemon
- `daemon-stop` - Stop daemon
- `daemon-status` - Check daemon status

**Key Features**:
- Colored output with emoji icons
- Progress bars for long operations
- Friendly error messages
- Cross-platform support (macOS, Linux, Windows)

**Dependencies**:
- `claudemem-store` - Storage backend
- `clap` - CLI argument parsing
- `tracing` - Logging

### 6. claudemem-api (HTTP REST API)

**Purpose**: RESTful HTTP API for remote access

**Endpoints**:
- `POST /api/observations` - Create observation
- `GET /api/observations/:id` - Get observation
- `GET /api/search` - Search observations
- `GET /api/timeline` - Timeline query
- `GET /api/sessions` - List sessions
- `GET /api/sessions/:id` - Get session
- `GET /api/summaries` - List summaries
- `POST /api/summaries` - Generate summary
- `GET /health` - Health check

**Dependencies**:
- `claudemem-core` - Core types
- `claudemem-store` - Storage backend
- `axum` - HTTP framework
- `tower-http` - Middleware (CORS, tracing)

### 7. claudemem-context (Context Building)

**Purpose**: Build and format context for Claude Code injection

**Key Features**:
- Token counting (tiktoken-rs)
- Text wrapping and formatting
- RAG block construction
- Priority-based selection

**Dependencies**:
- `claudemem-core` - Core types
- `tiktoken-rs` - Tokenization
- `textwrap` - Text formatting

### 8. claudemem-hats (Orchestration System)

**Purpose**: Event-driven orchestration inspired by Ralph

**Hat Pattern**: Each "hat" is an event handler with specific responsibilities

**Core Hats**:
1. **ObservationCaptureHat** - Capture observations from events
2. **CompressionHat** - AI-powered compression/summarization
3. **StorageHat** - Persist observations to storage
4. **RetrievalHat** - Hybrid search execution
5. **InjectionHat** - Format context for Claude Code

**Event Flow**:
```
tool.use → ObservationCaptureHat → observation.captured
         → CompressionHat → summary.created
         → StorageHat → data.committed
search.request → RetrievalHat → search.results
               → InjectionHat → context.injected
```

**Dependencies**:
- `claudemem-core` - Event system

### 9. claudemem-plugin (Claude Code Integration)

**Purpose**: Claude Code plugin integration layer

**Components**:
- **CLI Tool** - `claudemem-plugin` binary
- **Wrapper Scripts** - Shell scripts that parse JSON and invoke CLI
- **Plugin Manifest** - `.claude-plugin/plugin.json`
- **Hooks Configuration** - `.claude-plugin/hooks/hooks.json`

**Hooks (4 types)**:
1. `setup` - Plugin initialization
2. `session-start` - New Claude Code session
3. `post-tool-use` - After tool execution
4. `stop` - Session end

**Commands (2 slash commands)**:
1. `/do` - Execute code development tasks
2. `/make-plan` - Create implementation plans

**Modes (1 mode + 12 language variants)**:
1. `code` - Code development mode (English)
2. `code--zh` - Code development mode (Chinese)
3. ... (10 more language variants)

**Hook Flow**:
```
Claude Code → hooks.json → wrapper.sh → claudemem-plugin CLI → Daemon API
```

**Dependencies**:
- `claudemem-core` - Core types
- `reqwest` - HTTP client
- `clap` - CLI parsing
- `dirs` - Directory detection

### 10. claudemem-ffi (Node.js Bindings)

**Purpose**: Native Node.js module via napi-rs

**Exports**:
- Memory management functions
- Search functions
- Session functions
- Async/await support

**Dependencies**:
- `napi` / `napi-derive` - Node.js FFI
- `claudemem-core` - Core types

## Data Flow

### Observation Storage Flow

```
1. Claude Code executes tool
   ↓
2. Hook triggered (PostToolUse)
   ↓
3. Wrapper script parses JSON
   ↓
4. claudemem-plugin CLI invoked
   ↓
5. HTTP POST to Daemon API
   ↓
6. MemStore.store_memory()
   ↓
7. Write to WAL (crash-safe)
   ↓
8. Update indexes (Tantivy + HNSW)
   ↓
9. Compress and persist
   ↓
10. Return success
```

### Search Flow

```
1. User searches via MCP tool
   ↓
2. MCP server receives request
   ↓
3. MemStore.search(query)
   ↓
4. Parallel search:
   • Tantivy: BM25 keyword search
   • HNSW: Vector similarity search
   • Time: Temporal filtering
   ↓
5. RRF (Reciprocal Rank Fusion)
   ↓
6. Sort by combined score
   ↓
7. Return top N results
```

### Session Management Flow

```
1. Claude Code starts new session
   ↓
2. SessionStart hook triggered
   ↓
3. Create Session record
   ↓
4. SessionManager tracks active session
   ↓
5. Observations linked to session_id
   ↓
6. Session ends → generate Summary
   ↓
7. Mark session as completed
```

## Performance Characteristics

### Benchmarks (vs TypeScript)

| Metric | TypeScript | Rust | Improvement |
|--------|-----------|------|-------------|
| **Startup Time** | ~500ms | ~50ms | **10x faster** |
| **Memory Usage** | ~200MB | ~25MB | **8x less** |
| **Binary Size** | ~50MB | ~3MB | **94% smaller** |
| **Write Throughput** | ~500 ops/s | ~5000 ops/s | **10x faster** |
| **Search Latency** | ~200ms | ~50ms | **4x faster** |

### Storage Efficiency

- **Compression**: Zstandard achieves 3-5x compression ratio
- **Index Size**: Tantivy index ~10% of data size
- **WAL Overhead**: Circular WAL limited to 64MB

### Concurrency

- **Lock-Free Reads**: Multiple concurrent searches
- **Write Serialization**: Single writer for WAL consistency
- **Async I/O**: Tokio-based async operations

## Security Considerations

### Current Security Posture

✅ **Type Safety**: Rust prevents memory corruption vulnerabilities
✅ **Input Validation**: All inputs validated at API boundaries
✅ **SQL Injection**: Not applicable (no SQL database)
✅ **XSS**: Not applicable (no web UI)

⚠️ **Known Dependencies**:
- `bincode 1.3.3` - Unmaintained (accepted for v0.1.0, planned upgrade for v0.2.0)
- `lru 0.12.5` - Upstream via tantivy (no direct fix available)

**Documented in**: `SECURITY.md`

## Extension Points

### 1. Custom Adapters

Implement the `Adapter` trait to add new input sources:

```rust
pub trait Adapter: Send + Sync {
    fn adapt(&self, input: &str) -> Result<Observation, AdapterError>;
}
```

### 2. Custom Hooks

Implement the `Hook` trait to add event handlers:

```rust
pub trait Hook: Send + Sync {
    fn execute(&self, ctx: &HookContext) -> Result<HookResponse, HookError>;
}
```

### 3. Custom Hats

Implement the `Hat` trait to add event processors:

```rust
pub trait Hat: Send + Sync {
    fn subscriptions(&self) -> Vec<Topic>;
    fn handle(&self, event: &Event) -> Result<(), HatError>;
}
```

### 4. Storage Backends

Implement storage traits to add backends:

```rust
pub trait ObservationStore: Send + Sync {
    fn store_memory(&mut self, memory: Memory) -> Result<(), StorageError>;
    fn get_memory(&self, id: &str) -> Result<Option<Memory>, StorageError>;
}
```

## Migration Strategy

### From TypeScript to Rust

The project includes a complete migration tool:

```bash
# Import from TypeScript SQLite database
claudemem import --path ~/.claude-mem/database.db --store migrated.cmem
```

**Migration Features**:
- Reads SQLite database from TypeScript version
- Converts all observations, sessions, summaries
- Preserves timestamps and metadata
- Validates data integrity
- Creates compatible .cmem file

## Testing Strategy

### Unit Tests (309 tests)

- **claudemem-store**: 90 tests - Storage engine, WAL, search
- **claudemem-core**: 61 tests - Core types, traits, handlers
- **claudemem-mcp**: 13 tests - MCP protocol compliance
- **claudemem-api**: 22 tests - HTTP endpoints
- **claudemem-context**: 19 tests - Context building
- **claudemem-daemon**: 29 tests - Daemon lifecycle
- **claudemem-hats**: 3 tests - Hat system
- **Others**: 72 tests

### Integration Tests (41 tests)

- Plugin structure validation
- Hook system functionality
- MCP protocol compliance
- Data persistence verification
- Cross-platform compatibility

### Test Coverage

**Target**: >90% code coverage
**Current**: ~85% (measured by tarpaulin)

## Deployment Models

### 1. Standalone CLI

```bash
claudemem serve --store ~/.claude-mem/store.cmem --port 37777
```

### 2. Background Daemon

```bash
claudemem daemon-start --store ~/.claude-mem/store.cmem
# Managed by systemd/supervisord
```

### 3. Claude Code Plugin

```json
{
  "mcpServers": {
    "claudemem": {
      "command": "claudemem-mcp",
      "args": ["--store", "~/.claude-mem/store.cmem"]
    }
  }
}
```

## Monitoring and Observability

### Logging

**Framework**: `tracing` + `tracing-subscriber`

**Log Levels**:
- ERROR - Critical failures
- WARN - Warning conditions
- INFO - Informational messages
- DEBUG - Detailed diagnostics
- TRACE - Very detailed tracing

**Log Formats**:
- JSON (for log aggregation)
- Pretty (for development)

### Metrics (Planned for v0.2.0)

- Request latency (p50, p95, p99)
- Throughput (ops/sec)
- Error rates
- Storage metrics (WAL size, index size)

## Future Enhancements

### v0.2.0 Roadmap

1. **Metrics Export** - Prometheus/OpenTelemetry support
2. **Replication** - Multi-node replication for HA
3. **Sharding** - Horizontal scaling for large datasets
4. **Alternative Backends** - S3, PostgreSQL, Redis
5. **Web UI** - Browser-based viewer (like TypeScript version)
6. **Real-time Updates** - WebSocket support for live updates

---

**Conclusion**: ClaudeMem Rust provides a solid, production-ready foundation with clear extension points for future enhancements. The modular architecture enables independent evolution of components while maintaining backward compatibility.
