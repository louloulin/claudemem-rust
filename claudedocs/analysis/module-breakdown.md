# TypeScript Module Breakdown

**Generated:** 2026-02-06
**Source:** ../claude-mem/src/

## Module Inventory

### CLI Layer (cli/)

#### cli/hook-command.ts
**Purpose:** Main CLI entry point
**Dependencies:** shared/paths, utils/logger
**Lines:** ~200
**Complexity:** MEDIUM
**Migration:** REQUIRED (core integration)

**Key Functions:**
- Command routing
- Hook response generation
- Error handling

#### cli/stdin-reader.ts
**Purpose:** Read input from stdin
**Dependencies:** None
**Lines:** ~100
**Complexity:** LOW
**Migration:** REQUIRED (core I/O)

**Key Functions:**
- Line-by-line reading
- Buffer management
- EOF detection

#### cli/adapters/claude-code.ts
**Purpose:** Claude Code platform adapter
**Dependencies:** types/, handlers/
**Lines:** ~300
**Complexity:** MEDIUM
**Migration:** REQUIRED (primary platform)

**Key Functions:**
- Hook format translation
- Session ID extraction
- Mode detection

#### cli/adapters/cursor.ts
**Purpose:** Cursor IDE adapter
**Dependencies:** types/, handlers/
**Lines:** ~250
**Complexity:** MEDIUM
**Migration:** OPTIONAL (secondary platform)

**Key Functions:**
- Cursor-specific hooks
- File path handling
- Session management

#### cli/adapters/raw.ts
**Purpose:** Raw input/output adapter
**Dependencies:** handlers/
**Lines:** ~150
**Complexity:** LOW
**Migration:** REQUIRED (testing/debugging)

**Key Functions:**
- Direct I/O
- Minimal transformation

#### cli/handlers/context.ts
**Purpose:** Context generation handler
**Dependencies:** services/context, services/sqlite
**Lines:** ~400
**Complexity:** HIGH
**Migration:** REQUIRED (core feature)

**Key Functions:**
- Context request routing
- Token limit management
- Output formatting

#### cli/handlers/file-edit.ts
**Purpose:** File edit event handler
**Dependencies:** services/sqlite/Observations
**Lines:** ~200
**Complexity:** MEDIUM
**Migration:** REQUIRED (core feature)

**Key Functions:**
- File edit parsing
- Observation extraction
- Storage coordination

#### cli/handlers/observation.ts
**Purpose:** Observation storage handler
**Dependencies:** services/sqlite/Observations
**Lines:** ~150
**Complexity:** LOW
**Migration:** REQUIRED (core feature)

**Key Functions:**
- Observation validation
- Batch storage
- Error handling

#### cli/handlers/session-init.ts
**Purpose:** Session initialization handler
**Dependencies:** services/sqlite/Sessions
**Lines:** ~100
**Complexity:** LOW
**Migration:** REQUIRED (core feature)

**Key Functions:**
- Session creation
- ID generation
- Mode setting

#### cli/handlers/summarize.ts
**Purpose:** Summary generation handler
**Dependencies:** services/sqlite/Summaries
**Lines:** ~300
**Complexity:** MEDIUM
**Migration:** REQUIRED (core feature)

**Key Functions:**
- Summary trigger logic
- Token estimation
- Storage coordination

#### cli/handlers/user-message.ts
**Purpose:** User message handler
**Dependencies:** services/sqlite/Observations
**Lines:** ~150
**Complexity:** LOW
**Migration:** REQUIRED (core feature)

**Key Functions:**
- Message parsing
- User intent detection
- Routing logic

### SQLite Layer (services/sqlite/)

#### services/sqlite/Database.ts
**Purpose:** Database connection and setup
**Dependencies:** bun:sqlite, migrations/runner
**Lines:** ~150
**Complexity:** MEDIUM
**Migration:** REQUIRED (core infrastructure)

**Key Functions:**
- Connection management
- PRAGMA optimization
- Migration orchestration
- Instance pooling

**Migration Notes:**
- Replace bun:sqlite with rusqlite or SQLx
- Port PRAGMA settings
- Implement connection pooling
- Migration system integration

#### services/sqlite/Observations.ts
**Purpose:** Observations module facade
**Dependencies:** observations/*
**Lines:** ~10
**Complexity:** LOW
**Migration:** REQUIRED (re-export only)

#### services/sqlite/observations/store.ts
**Purpose:** Store observations
**Dependencies:** Database, observations/types
**Lines:** ~200
**Complexity:** MEDIUM
**Migration:** REQUIRED (core CRUD)

**Key Functions:**
- Insert observation
- Batch insert
- Transaction management
- Index optimization

**Migration Notes:**
- Prepared statements
- Batch insert optimization
- Transaction boundaries
- Index maintenance

#### services/sqlite/observations/get.ts
**Purpose:** Retrieve observations
**Dependencies:** Database, observations/types
**Lines:** ~300
**Complexity:** MEDIUM
**Migration:** REQUIRED (core CRUD)

**Key Functions:**
- By ID lookup
- By session lookup
- By type lookup
- Pagination support

**Migration Notes:**
- Query optimization
- Pagination logic
- Result mapping
- Caching strategy

#### services/sqlite/observations/recent.ts
**Purpose:** Get recent observations
**Dependencies:** Database, observations/types
**Lines:** ~150
**Complexity:** LOW
**Migration:** REQUIRED (core feature)

**Key Functions:**
- Time-based filtering
- Limit enforcement
- Sorting

**Migration Notes:**
- Index on timestamp
- Efficient time queries
- Result limiting

#### services/sqlite/observations/files.ts
**Purpose:** File-based observation queries
**Dependencies:** Database, observations/types
**Lines:** ~200
**Complexity:** MEDIUM
**Migration:** REQUIRED (core feature)

**Key Functions:**
- By file path
- Glob pattern matching
- File aggregation

**Migration Notes:**
- Path indexing
- Pattern matching
- Efficient file queries

#### services/sqlite/Sessions.ts
**Purpose:** Sessions module facade
**Dependencies:** sessions/*
**Lines:** ~10
**Complexity:** LOW
**Migration:** REQUIRED (re-export only)

#### services/sqlite/sessions/create.ts
**Purpose:** Create sessions
**Dependencies:** Database, sessions/types
**Lines:** ~150
**Complexity:** LOW
**Migration:** REQUIRED (core CRUD)

**Key Functions:**
- Session creation
- ID generation
- Default values

**Migration Notes:**
- UUID generation
- Validation
- Transaction safety

#### services/sqlite/sessions/get.ts
**Purpose:** Retrieve sessions
**Dependencies:** Database, sessions/types
**Lines:** ~250
**Complexity:** MEDIUM
**Migration:** REQUIRED (core CRUD)

**Key Functions:**
- By ID lookup
- By project lookup
- Recent sessions
- Session stats

**Migration Notes:**
- Efficient joins
- Stats aggregation
- Caching strategy

#### services/sqlite/Summaries.ts
**Purpose:** Summaries module facade
**Dependencies:** summaries/*
**Lines:** ~10
**Complexity:** LOW
**Migration:** REQUIRED (re-export only)

#### services/sqlite/summaries/store.ts
**Purpose:** Store summaries
**Dependencies:** Database, summaries/types
**Lines:** ~150
**Complexity:** MEDIUM
**Migration:** REQUIRED (core CRUD)

**Key Functions:**
- Insert summary
- Update summary
- Token validation
- Compression check

**Migration Notes:**
- Token counting accuracy
- Compression optimization
- Deduplication

#### services/sqlite/summaries/get.ts
**Purpose:** Retrieve summaries
**Dependencies:** Database, summaries/types
**Lines:** ~250
**Complexity:** MEDIUM
**Migration:** REQUIRED (core CRUD)

**Key Functions:**
- By ID lookup
- By session lookup
- Recent summaries
- Effective summary selection

**Migration Notes:**
- Selection algorithm
- Caching strategy
- Join optimization

#### services/sqlite/summaries/recent.ts
**Purpose:** Get recent summaries
**Dependencies:** Database, summaries/types
**Lines:** ~100
**Complexity:** LOW
**Migration:** REQUIRED (core feature)

**Key Functions:**
- Time-based filtering
- Limit enforcement

**Migration Notes:**
- Index optimization
- Efficient queries

#### services/sqlite/Prompts.ts
**Purpose:** Prompts module facade
**Dependencies:** prompts/*
**Lines:** ~10
**Complexity:** LOW
**Migration:** REQUIRED (re-export only)

#### services/sqlite/prompts/store.ts
**Purpose:** Store prompts
**Dependencies:** Database, prompts/types
**Lines:** ~150
**Complexity:** LOW
**Migration:** REQUIRED (core CRUD)

**Key Functions:**
- Insert prompt
- Batch insert
- Role validation

**Migration Notes:**
- Role enum
- Batch optimization

#### services/sqlite/prompts/get.ts
**Purpose:** Retrieve prompts
**Dependencies:** Database, prompts/types
**Lines:** ~200
**Complexity:** MEDIUM
**Migration:** REQUIRED (core CRUD)

**Key Functions:**
- By session lookup
- By role filtering
- Chronological ordering

**Migration Notes:**
- Efficient ordering
- Role filtering
- Result pagination

#### services/sqlite/Timeline.ts
**Purpose:** Timeline queries
**Dependencies:** Database
**Lines:** ~300
**Complexity:** HIGH
**Migration:** REQUIRED (core feature)

**Key Functions:**
- Multi-table joins
- Chronological ordering
- Event aggregation
- Session boundaries

**Migration Notes:**
- Complex JOIN queries
- Aggregation logic
- Performance optimization
- Index strategy

**Critical:** Timeline queries are performance-sensitive

#### services/sqlite/SessionSearch.ts
**Purpose:** Search functionality
**Dependencies:** Database
**Lines:** ~400
**Complexity:** HIGH
**Migration:** REQUIRED (core feature)

**Key Functions:**
- Full-text search
- Pattern matching
- Relevance scoring
- Result ranking

**Migration Notes:**
- FTS5 integration
- Query optimization
- Scoring algorithms
- Index maintenance

**Critical:** Search is a key feature requiring optimization

#### services/sqlite/SessionStore.ts
**Purpose:** High-level session API
**Dependencies:** Sessions, Observations, Summaries
**Lines:** ~500
**Complexity:** HIGH
**Migration:** REQUIRED (core API)

**Key Functions:**
- Session lifecycle
- Batch operations
- Transaction coordination
- Cache management

**Migration Notes:**
- High-level API design
- Transaction orchestration
- Cache invalidation

#### services/sqlite/PendingMessageStore.ts
**Purpose:** Background queue
**Dependencies:** Database
**Lines:** ~300
**Complexity:** MEDIUM
**Migration:** REQUIRED (queue system)

**Key Functions:**
- Queue operations
- Message processing
- Retry logic
- Error handling

**Migration Notes:**
- Queue data structure
- Concurrency control
- Retry mechanisms

#### services/sqlite/Import.ts
**Purpose:** Import facade
**Dependencies:** Import/*
**Lines:** ~10
**Complexity:** LOW
**Migration:** REQUIRED (re-export only)

#### services/sqlite/import/bulk.ts
**Purpose:** Bulk import operations
**Dependencies:** Database
**Lines:** ~400
**Complexity:** HIGH
**Migration:** REQUIRED (migration tooling)

**Key Functions:**
- Batch insert optimization
- Progress tracking
- Error recovery
- Transaction batching

**Migration Notes:**
- Performance critical
- Large transaction handling
- Progress reporting

#### services/sqlite/migrations.ts
**Purpose:** Migration definitions
**Dependencies:** migrations/*
**Lines:** ~20
**Complexity:** LOW
**Migration:** REQUIRED (schema versioning)

**Key Functions:**
- Migration registration
- Version tracking

**Migration Notes:**
- Migration system design
- Version management

#### services/sqlite/migrations/runner.ts
**Purpose:** Migration execution
**Dependencies:** Database, migrations
**Lines:** ~300
**Complexity:** MEDIUM
**Migration:** REQUIRED (infrastructure)

**Key Functions:**
- Migration application
- Rollback support
- Version tracking
- Transaction safety

**Migration Notes:**
- Transaction safety
- Rollback logic
- Version validation

### Context Layer (services/context/)

#### services/Context.ts
**Purpose:** Context module facade
**Dependencies:** context/*
**Lines:** ~5
**Complexity:** LOW
**Migration:** REQUIRED (re-export only)

#### services/context/ContextBuilder.ts
**Purpose:** Context orchestration
**Dependencies:** ContextConfigLoader, ObservationCompiler, sections/*
**Lines:** ~400
**Complexity:** HIGH
**Migration:** REQUIRED (core feature)

**Key Functions:**
- Context assembly
- Section ordering
- Token budgeting
- Configuration loading

**Migration Notes:**
- Complex orchestration
- Token budgeting
- Configuration management
- Section composition

**Critical:** Core value proposition

#### services/context/ContextConfigLoader.ts
**Purpose:** Configuration management
**Dependencies:** types/
**Lines:** ~200
**Complexity:** MEDIUM
**Migration:** REQUIRED (core feature)

**Key Functions:**
- Config file parsing
- Default values
- Validation
- Caching

**Migration Notes:**
- YAML/TOML parsing
- Validation logic
- Caching strategy

#### services/context/ObservationCompiler.ts
**Purpose:** Observation processing
**Dependencies:** services/sqlite
**Lines:** ~300
**Complexity:** MEDIUM
**Migration:** REQUIRED (core feature)

**Key Functions:**
- Observation filtering
- Content compilation
- Deduplication
- Relevance scoring

**Migration Notes:**
- Filtering algorithm
- Compilation logic
- Performance optimization

#### services/context/TokenCalculator.ts
**Purpose:** Token estimation
**Dependencies:** None
**Lines:** ~200
**Complexity:** MEDIUM
**Migration:** REQUIRED (core feature)

**Key Functions:**
- Token counting
- Budget tracking
- Estimation algorithms

**Migration Notes:**
- Counting accuracy
- Budget management
- Estimation heuristics

**Critical:** Accuracy affects context quality

#### services/context/formatters/ColorFormatter.ts
**Purpose:** ANSI color formatting
**Dependencies:** sections/*
**Lines:** ~150
**Complexity:** MEDIUM
**Migration:** REQUIRED (CLI output)

**Key Functions:**
- ANSI code generation
- Color themes
- Terminal detection

**Migration Notes:**
- ANSI code library
- Theme management
- Terminal compatibility

#### services/context/formatters/MarkdownFormatter.ts
**Purpose:** Markdown formatting
**Dependencies:** sections/*
**Lines:** ~150
**Complexity:** MEDIUM
**Migration:** REQUIRED (documentation)

**Key Functions:**
- Markdown generation
- Code block formatting
- Link handling

**Migration Notes:**
- Markdown library
- Code formatting
- Link resolution

#### services/context/sections/HeaderRenderer.ts
**Purpose:** Context header
**Dependencies:** ContextBuilder
**Lines:** ~100
**Complexity:** LOW
**Migration:** REQUIRED (UI)

**Key Functions:**
- Session info display
- Stats display
- Metadata formatting

#### services/context/sections/SummaryRenderer.ts
**Purpose:** Summary section
**Dependencies:** services/sqlite/Summaries
**Lines:** ~200
**Complexity:** MEDIUM
**Migration:** REQUIRED (core feature)

**Key Functions:**
- Summary selection
- Display formatting
- Token tracking

**Migration Notes:**
- Selection algorithm
- Formatting logic
- Token counting

#### services/context/sections/TimelineRenderer.ts
**Purpose:** Timeline section
**Dependencies:** services/sqlite/Timeline
**Lines:** ~300
**Complexity:** HIGH
**Migration:** REQUIRED (core feature)

**Key Functions:**
- Timeline rendering
- Event grouping
- Time formatting
- Truncation logic

**Migration Notes:**
- Complex rendering
- Time formatting
- Truncation algorithms

#### services/context/sections/FooterRenderer.ts
**Purpose:** Context footer
**Dependencies:** ContextBuilder
**Lines:** ~100
**Complexity:** LOW
**Migration:** REQUIRED (UI)

**Key Functions:**
- Token usage display
- Footer info
- Formatting

### Server Layer (services/server/)

#### services/server/Server.ts
**Purpose:** HTTP server
**Dependencies:** express, Middleware, ErrorHandler
**Lines:** ~400
**Complexity:** MEDIUM
**Migration:** REQUIRED (HTTP API)

**Key Functions:**
- Express setup
- Route registration
- Middleware pipeline
- Error handling

**Migration Notes:**
- Express → Axum
- Middleware adaptation
- Route translation

#### services/server/Middleware.ts
**Purpose:** HTTP middleware
**Dependencies:** utils/logger
**Lines:** ~200
**Complexity:** LOW
**Migration:** REQUIRED (HTTP API)

**Key Functions:**
- Logging
- CORS
- Error catching
- Request tracking

**Migration Notes:**
- Axum middleware
- Request/response handling

#### services/server/ErrorHandler.ts
**Purpose:** Error handling
**Dependencies:** utils/logger
**Lines:** ~150
**Complexity:** LOW
**Migration:** REQUIRED (HTTP API)

**Key Functions:**
- Error formatting
- HTTP status codes
- Error responses

**Migration Notes:**
- Error types
- Response formatting

### Domain Services (services/domain/)

#### services/domain/ModeManager.ts
**Purpose:** Mode management
**Dependencies:** domain/types
**Lines:** ~300
**Complexity:** MEDIUM
**Migration:** REQUIRED (business logic)

**Key Functions:**
- Mode transitions
- State management
- Mode validation

**Migration Notes:**
- State machine
- Transition logic
- Validation rules

### Infrastructure Services (services/infrastructure/)

#### services/infrastructure/GracefulShutdown.ts
**Purpose:** Shutdown handling
**Dependencies:** None
**Lines:** ~200
**Complexity:** LOW
**Migration:** REQUIRED (reliability)

**Key Functions:**
- Signal handling
- Cleanup coordination
- Timeout management

**Migration Notes:**
- Signal handling in Rust
- Cleanup orchestration
- Tokio signals

#### services/infrastructure/HealthMonitor.ts
**Purpose:** Health monitoring
**Dependencies:** None
**Lines:** ~150
**Complexity:** LOW
**Migration:** OPTIONAL (observability)

**Key Functions:**
- Health checks
- Metrics collection
- Status reporting

#### services/infrastructure/ProcessManager.ts
**Purpose:** Process management
**Dependencies:** None
**Lines:** ~200
**Complexity:** LOW
**Migration:** OPTIONAL (infrastructure)

**Key Functions:**
- Process spawning
- Lifecycle management
- Cleanup

### Queue Services (services/queue/)

#### services/queue/SessionQueueProcessor.ts
**Purpose:** Background processing
**Dependencies:** services/sqlite
**Lines:** ~400
**Complexity:** MEDIUM
**Migration:** REQUIRED (async processing)

**Key Functions:**
- Queue processing
- Job scheduling
- Error handling
- Retry logic

**Migration Notes:**
- Tokio tasks
- Channel communication
- Retry mechanisms

### MCP Server (servers/)

#### servers/mcp-server.ts
**Purpose:** MCP protocol server
**Dependencies:** @modelcontextprotocol/sdk, services/
**Lines:** ~9,800
**Complexity:** HIGH
**Migration:** OPTIONAL (FFI bridge)

**Key Functions:**
- Tool registration
- Request handling
- Resource management
- Protocol implementation

**Migration Notes:**
- Keep in TypeScript
- Use FFI bridge
- Protocol handling in JS

### SDK (sdk/)

#### sdk/index.ts
**Purpose:** Public SDK exports
**Dependencies:** parser, prompts
**Lines:** ~50
**Complexity:** LOW
**Migration:** OPTIONAL (external API)

**Key Functions:**
- Public API
- Re-exports

#### sdk/parser.ts
**Purpose:** Parser utilities
**Dependencies:** None
**Lines:** ~200
**Complexity:** MEDIUM
**Migration:** OPTIONAL (external API)

**Key Functions:**
- Context parsing
- Format detection
- Content extraction

#### sdk/prompts.ts
**Purpose:** Prompt templates
**Dependencies:** None
**Lines:** ~200
**Complexity:** LOW
**Migration:** OPTIONAL (external API)

**Key Functions:**
- Template management
- Prompt generation

## Summary Statistics

**Total Modules:** ~163 TypeScript files
**Total Lines:** ~15,000+ (estimated)
**High Complexity:** 10 modules
**Medium Complexity:** 35 modules
**Low Complexity:** 118 modules

**Migration Priority:**
- REQUIRED (Core): ~70 modules
- OPTIONAL (Integration): ~50 modules
- KEEP (TypeScript): ~43 modules (UI, MCP)

## Critical Path

1. Database.ts → Connection management
2. observations/store.ts, get.ts → Core CRUD
3. sessions/create.ts, get.ts → Session management
4. summaries/store.ts, get.ts → Summaries
5. Timeline.ts → Complex queries
6. SessionSearch.ts → Search functionality
7. ContextBuilder.ts → Context generation
8. TimelineRenderer.ts → Rendering
9. cli/handlers/* → CLI integration
10. FFI bridge → Node.js integration

## Recommendations

### Phase 1: Foundation (✅ Complete)
- Core types
- Basic storage
- Simple CRUD

### Phase 2: Core Features (🔄 Current)
- Complex queries (Timeline, Search)
- Context generation
- Advanced CRUD

### Phase 3: Integration (⏳ Next)
- CLI handlers
- FFI bridge
- HTTP API

### Phase 4: Polish (⏳ Later)
- Optimization
- Testing
- Documentation

### Keep in TypeScript
- React UI
- MCP server (use FFI)
- External SDK
