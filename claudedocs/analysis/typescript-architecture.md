# Claude-Mem TypeScript Codebase Architecture Analysis

**Analysis Date:** 2026-02-06
**Version:** 9.0.16
**Repository:** https://github.com/thedotmack/claude-mem

## Executive Summary

Claude-mem is a sophisticated memory compression system for Claude Code, built in TypeScript with 163 source files (~2.6MB). It uses SQLite for persistence and implements the Model Context Protocol (MCP) for integration with Claude Code.

**Key Statistics:**
- **Language:** TypeScript (163 .ts files)
- **Runtime:** Node.js >=18.0.0 / Bun >=1.0.0
- **Database:** SQLite (bun:sqlite)
- **License:** AGPL-3.0
- **Total Lines:** ~4,446 in SQLite module alone

## High-Level Architecture

```
┌─────────────────┐
│  Claude Code    │
│  (Hook Trigger) │
└────────┬────────┘
         │ stdin
         ▼
┌─────────────────┐
│   CLI Layer     │
│  - Adapters     │
│  - Handlers     │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ Services Layer  │
│  - Context      │
│  - SQLite       │
│  - Domain       │
│  - Queue        │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│  Storage Layer  │
│   (SQLite DB)   │
└─────────────────┘
```

## Directory Structure

### Core Directories

#### `src/cli/` - Command-Line Interface
**Purpose:** Entry point for Claude Code integration

**Components:**
- `adapters/`: Platform-specific adapters
  - `claude-code.ts`: Claude Code integration
  - `cursor.ts`: Cursor IDE integration
  - `raw.ts`: Raw input/output mode
- `handlers/`: Command handlers
  - `context.ts`: Context generation commands
  - `file-edit.ts`: File editing operations
  - `observation.ts`: Observation storage
  - `session-init.ts`: Session initialization
  - `summarize.ts`: Summary generation
  - `user-message.ts`: User message handling

**Complexity:** MEDIUM
**Migration Priority:** HIGH (user-facing)

#### `src/services/sqlite/` - Database Layer
**Purpose:** All database operations and data persistence

**Components:**
- `Database.ts`: Connection management, migrations, performance optimizations
- `Observations/`: Observation CRUD operations
  - `store.ts`: Store new observations
  - `get.ts`: Retrieve observations
  - `recent.ts`: Get recent observations
  - `files.ts`: File-based operations
- `Sessions/`: Session management
  - `create.ts`: Create sessions
  - `get.ts`: Retrieve sessions
  - `types.ts`: Session types
- `Summaries/`: Summary operations
  - `store.ts`: Store summaries
  - `get.ts`: Retrieve summaries
  - `recent.ts`: Recent summaries
- `Prompts/`: Prompt storage
  - `store.ts`: Store prompts
  - `get.ts`: Retrieve prompts
- `Timeline.ts`: Timeline queries
- `SessionSearch.ts`: Search functionality
- `PendingMessageStore.ts`: Background queue
- `migrations/`: Schema versioning system

**Key Optimizations:**
```typescript
PRAGMA journal_mode = WAL;        // Write-Ahead Logging
PRAGMA synchronous = NORMAL;      // Balanced safety/performance
PRAGMA foreign_keys = ON;         // Referential integrity
PRAGMA temp_store = memory;       // In-memory temp tables
PRAGMA mmap_size = 256MB;         // Memory-mapped I/O
PRAGMA cache_size = 10000;        // 10,000 pages cache
```

**Complexity:** HIGH (~4,446 lines)
**Migration Priority:** CRITICAL (core functionality)

#### `src/services/context/` - Context Generation
**Purpose:** Generate compressed context from stored data

**Components:**
- `ContextBuilder.ts`: Orchestrates context assembly
- `ContextConfigLoader.ts`: Loads configuration
- `ObservationCompiler.ts`: Compiles observations for output
- `TokenCalculator.ts`: Estimates token usage
- `formatters/`:
  - `ColorFormatter.ts`: ANSI color formatting
  - `MarkdownFormatter.ts`: Markdown formatting
- `sections/`:
  - `HeaderRenderer.ts`: Context header
  - `SummaryRenderer.ts`: Summary section
  - `TimelineRenderer.ts`: Timeline section
  - `FooterRenderer.ts`: Context footer

**Complexity:** MEDIUM-HIGH
**Migration Priority:** HIGH (core value proposition)

#### `src/servers/mcp-server.ts` - MCP Protocol
**Purpose:** Model Context Protocol server implementation

**Features:**
- MCP tool registration
- Resource management
- Request/response handling
- Error handling

**Complexity:** MEDIUM (~9,800 lines)
**Migration Priority:** MEDIUM (can use FFI bridge)

#### `src/services/domain/` - Domain Logic
**Purpose:** Business logic and state management

**Components:**
- `ModeManager.ts`: Manages operational modes

**Complexity:** LOW-MEDIUM
**Migration Priority:** MEDIUM

#### `src/services/infrastructure/` - Infrastructure
**Purpose:** System-level operations

**Components:**
- `GracefulShutdown.ts`: Clean shutdown handling
- `HealthMonitor.ts`: Health check monitoring
- `ProcessManager.ts`: Process lifecycle management

**Complexity:** LOW
**Migration Priority:** LOW

#### `src/services/queue/` - Background Processing
**Purpose:** Asynchronous task processing

**Components:**
- `SessionQueueProcessor.ts`: Queue processing logic

**Complexity:** MEDIUM
**Migration Priority:** MEDIUM

#### `src/ui/` - Web UI
**Purpose:** React-based web viewer for memory data

**Components:**
- React components
- Viewer interface
- Asset management

**Complexity:** HIGH
**Migration Priority:** LOW (keep in TypeScript)

## Data Models

### Core Entities

#### Observation
```typescript
interface Observation {
  id: string;          // Unique identifier
  sessionId: string;   // Parent session
  type: string;        // Observation type
  content: string;     // Observation content
  timestamp: number;   // Unix timestamp
  metadata?: any;      // Optional metadata
}
```

#### Session
```typescript
interface Session {
  id: string;          // Unique identifier
  projectId: string;   // Project identifier
  startTime: number;   // Session start time
  endTime?: number;    // Session end time
  mode?: string;       // Operational mode
}
```

#### Summary
```typescript
interface Summary {
  id: string;          // Unique identifier
  sessionId: string;   // Parent session
  content: string;     // Summary content
  tokens: number;      // Token count
  timestamp: number;   // Creation timestamp
}
```

#### Prompt
```typescript
interface Prompt {
  id: string;          // Unique identifier
  content: string;     // Prompt content
  role: string;        // User/assistant/system
  timestamp: number;   // Timestamp
}
```

## Dependencies

### Runtime Dependencies

**Claude Integration:**
- `@anthropic-ai/claude-agent-sdk`: Claude API integration

**MCP Protocol:**
- `@modelcontextprotocol/sdk`: Model Context Protocol implementation

**Web Server:**
- `express`: HTTP server
- `cors`: Cross-origin resource sharing

**UI:**
- `react`, `react-dom`: UI framework

**Data Processing:**
- `yaml`: YAML parsing
- `zod-to-json-schema`: Schema validation
- `handlebars`: Template rendering
- `glob`: File pattern matching

### Build Dependencies

- `esbuild`: Fast bundler
- `typescript`: TypeScript compiler

**Key Insight:** Most dependencies are for integrations (MCP, Claude SDK). Core logic is relatively self-contained.

## Data Flow

### 1. Observation Capture
```
Claude Code Hook
    → stdin
    → CLI Handler (observation.ts)
    → Adapter (claude-code.ts)
    → SQLite Store (Observations/store.ts)
    → Database
```

### 2. Context Generation
```
Request Context
    → CLI Handler (context.ts)
    → ContextBuilder
    → TokenCalculator
    → ObservationCompiler
    → Renderers (Header, Summary, Timeline, Footer)
    → Formatter (Markdown/Color)
    → stdout → Claude Code
```

### 3. Session Management
```
Session Start
    → CLI Handler (session-init.ts)
    → Sessions/create.ts
    → Database
    → Session ID returned
```

## Performance Characteristics

### Strengths
- **Fast Startup:** Bun runtime optimization
- **Concurrent Access:** WAL mode allows readers during writes
- **Memory Efficiency:** Aggressive caching, memory-mapped I/O
- **Throughput:** Async operations, optimized queries

### Bottlenecks
- **Single-threaded:** JavaScript event loop (mitigated by async)
- **Memory Pressure:** Large in-memory caches
- **I/O Bound:** SQLite disk operations

### Performance Targets for Rust Migration
- **Startup:** <100ms (TypeScript: ~200ms)
- **Memory:** <50MB baseline
- **Write Throughput:** >1000 ops/s
- **Search Latency:** <100ms

## Technical Debt & Risks

### 1. Tight Coupling to bun:sqlite
**Risk:** Requires significant rewrite for rusqlite/SQLx
**Impact:** HIGH
**Mitigation:** Abstract database layer, use trait-based design

### 2. Heavy String Manipulation
**Risk:** Rust ownership model complexity
**Impact:** MEDIUM
**Mitigation:** Careful API design, use Cow<str>

### 3. Template-Based Formatting
**Risk:** No native Rust templating
**Impact:** MEDIUM
**Mitigation:** Use Askama or implement custom formatter

### 4. Async Throughout
**Risk:** Async/await conversion complexity
**Impact:** HIGH
**Mitigation:** Use tokio, careful runtime management

### 5. React UI Dependency
**Risk:** Complex to port to Rust
**Impact:** LOW
**Mitigation:** Keep UI in TypeScript, FFI bridge only

## Migration Complexity Assessment

### HIGH Complexity
1. **SQLite Layer** (~4,446 lines)
   - 20+ modules
   - Complex queries (JOINs, aggregations)
   - Migration system
   - Transaction management

2. **Context Generation** (~3,000 lines)
   - Template-heavy rendering
   - Token counting accuracy
   - Multi-format output

3. **MCP Server** (~9,800 lines)
   - Protocol implementation
   - Tool routing
   - Async request handling

### MEDIUM Complexity
1. **CLI Adapters**
   - Platform-specific integrations
   - Hook system
   - stdin/stdout handling

2. **Formatters and Renderers**
   - String manipulation
   - Color codes
   - Markdown formatting

3. **Search Functionality**
   - Query optimization
   - Indexing strategy

### LOW Complexity
1. **Domain Services**
   - Simple state machines
   - Mode transitions

2. **Types and Interfaces**
   - Direct translation to Rust structs

3. **Utility Functions**
   - Straightforward porting

## Recommendations

### 1. Keep in TypeScript
- **React UI:** Too complex to justify migration
- **MCP Protocol:** Can use FFI bridge to TypeScript implementation
- **CLI Adapters:** Keep for platform compatibility

### 2. Prioritize for Migration
- **SQLite Layer:** Core data operations, performance critical
- **Context Generation:** Core value proposition
- **Domain Logic:** Business rules

### 3. Phased Approach
1. **Phase 1:** Core types and storage (✅ Complete)
2. **Phase 2:** Advanced queries and search (🔄 In Progress)
3. **Phase 3:** CLI and FFI bridge (⏳ Pending)
4. **Phase 4:** Optimization and tuning (⏳ Pending)
5. **Phase 5:** Testing and validation (⏳ Pending)

### 4. Architecture Decisions
- **Storage:** Use Memvid-inspired single-file design
- **Async:** Tokio runtime throughout
- **Database:** SQLx with compile-time query checking
- **FFI:** napi-rs for Node.js compatibility
- **Error Handling:** Result<T, E> and thiserror

## Success Metrics

### Functional Requirements
- ✅ All core types implemented
- ✅ Storage layer functional
- 🔄 FFI bridge complete
- ⏳ MCP integration working
- ⏳ CLI fully functional
- ⏳ Data migration validated

### Performance Requirements
- ⏳ Startup <100ms
- ⏳ Memory <50MB
- ⏳ Throughput >1000 ops/s
- ⏳ Search <100ms

### Quality Requirements
- ⏳ >80% test coverage
- ⏳ All benchmarks passing
- ⏳ Zero compatibility regressions
- ⏳ Comprehensive documentation

## Conclusion

The TypeScript codebase is well-structured but complex, with heavy reliance on runtime-specific features (bun:sqlite, async/await, React). The migration to Rust offers significant performance opportunities but requires careful planning and phased implementation.

**Key Takeaways:**
1. Core logic is self-contained and suitable for migration
2. Database layer is most critical and complex
3. UI and MCP can remain in TypeScript with FFI bridge
4. Performance improvements are achievable with careful design
5. Comprehensive testing is essential for compatibility
