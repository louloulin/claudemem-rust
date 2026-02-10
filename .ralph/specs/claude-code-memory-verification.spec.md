# ClaudeMem Rust Memory Functionality Verification Specification

## Summary

This specification defines comprehensive end-to-end verification tests for claudemem-rust's memory functionality integrated with Claude Code via the Model Context Protocol (MCP). The verification ensures that all memory operations (store, retrieve, search, timeline) work correctly through the MCP interface when used by Claude Code.

**Objective**: Verify that claudemem-rust provides complete and reliable memory functionality for Claude Code through MCP integration, ensuring feature parity with the TypeScript version.

## System Under Test

### Components
1. **claudemem-mcp** - MCP server implementing JSON-RPC 2.0 protocol
2. **claudemem-store** - Core storage engine with WAL and data segments
3. **Claude Code** - AI coding assistant using MCP to access memory
4. **Storage Backend** - `~/.claude-mem/store.cmem` (binary format with WAL)

### MCP Integration Points
- **Tools API** - 4 tools: `__IMPORTANT`, `search`, `timeline`, `get_observations`
- **Resources API** - 2 resources: `sessions`, `summaries`
- **Prompts API** - 4 templates: `summarize`, `search-help`, `session-context`, `code-analysis`

## Acceptance Criteria

### AC1: Memory Storage Operations

**GIVEN** Claude Code is running with claudemem MCP configured
**AND** the MCP server is connected to a claudemem store

**WHEN** Claude Code stores a memory with:
- Memory type: `IMPORTANT` or `NORMAL`
- Content: "Test memory for verification"
- Tags: ["test", "verification"]
- Session ID: "test-session-001"

**THEN** the system SHALL:
1. Return success response with memory ID
2. Persist the memory to the WAL within 100ms
3. Return memory ID matching format: `mem-[timestamp]-[hex]`
4. Memory shall be retrievable immediately after storage

**Example Request**:
```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "tools/call",
  "params": {
    "name": "__IMPORTANT",
    "arguments": {
      "content": "Critical implementation detail",
      "tags": ["architecture", "api"]
    }
  }
}
```

**Example Response**:
```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": {
    "content": [
      {
        "type": "text",
        "text": "✅ Stored IMPORTANT memory: mem-1770636253-a1b2"
      }
    ]
  }
}
```

### AC2: Memory Retrieval Operations

**GIVEN** At least one memory exists in the store
**AND** The memory has a known ID

**WHEN** Claude Code retrieves the memory by ID via the `sessions` resource

**THEN** the system SHALL:
1. Return the complete memory object
2. Include all fields: id, memory_type, content, tags, created_at
3. Preserve exact content encoding (UTF-8)
4. Return within 50ms for stores with <1000 memories

**Example Request**:
```json
{
  "jsonrpc": "2.0",
  "id": 2,
  "method": "resources/read",
  "params": {
    "uri": "sessions://mem-1770636253-a1b2"
  }
}
```

**Example Response**:
```json
{
  "jsonrpc": "2.0",
  "id": 2,
  "result": {
    "contents": [
      {
        "uri": "sessions://mem-1770636253-a1b2",
        "mimeType": "application/json",
        "text": "{\"id\":\"mem-1770636253-a1b2\",\"memory_type\":\"IMPORTANT\",\"content\":\"Critical implementation detail\",\"tags\":[\"architecture\",\"api\"],\"created_at\":\"2026-02-09T11:27:33Z\"}"
      }
    ]
  }
}
```

### AC3: Memory Search Functionality

**GIVEN** At least 10 memories exist with various tags and content
**AND** Memories contain keywords: "authentication", "database", "api"

**WHEN** Claude Code searches for memories with query "authentication"

**THEN** the system SHALL:
1. Return only memories matching the search query
2. Support full-text search across content and tags
3. Return results ranked by relevance
4. Limit results to top 10 matches by default
5. Return within 200ms for stores with <1000 memories

**Example Request**:
```json
{
  "jsonrpc": "2.0",
  "id": 3,
  "method": "tools/call",
  "params": {
    "name": "search",
    "arguments": {
      "query": "authentication",
      "limit": 10
    }
  }
}
```

**Example Response**:
```json
{
  "jsonrpc": "2.0",
  "id": 3,
  "result": {
    "content": [
      {
        "type": "text",
        "text": "Found 3 memories matching 'authentication':\n\n1. mem-1770636200-x1y2 [IMPORTANT]\n   Tags: security, authentication, oauth\n   Created: 2026-02-09T11:23:20Z\n   Content: Use OAuth 2.0 for third-party authentication...\n\n2. mem-1770636150-a3b4 [NORMAL]\n   Tags: api, auth, jwt\n   Created: 2026-02-09T11:22:30Z\n   Content: JWT tokens expire after 24 hours...\n\n3. mem-1770636100-c5d6 [NORMAL]\n   Tags: backend, auth\n   Created: 2026-02-09T11:21:40Z\n   Content: Session stored in Redis..."
      }
    ]
  }
}
```

### AC4: Timeline Query Operations

**GIVEN** A session has 5 observations with different types
**AND** Observation types: bugfix, feature, decision, discovery

**WHEN** Claude Code queries the timeline for the session

**THEN** the system SHALL:
1. Return observations in chronological order
2. Include all observation types
3. Return complete observation metadata (id, timestamp, type, content)
4. Support filtering by observation_type
5. Support time range queries (start/end timestamps)

**Example Request**:
```json
{
  "jsonrpc": "2.0",
  "id": 4,
  "method": "tools/call",
  "params": {
    "name": "timeline",
    "arguments": {
      "session_id": "session-20260209-001",
      "observation_types": ["decision", "bugfix"]
    }
  }
}
```

**Example Response**:
```json
{
  "jsonrpc": "2.0",
  "id": 4,
  "result": {
    "content": [
      {
        "type": "text",
        "text": "Timeline for session 'session-20260209-001':\n\n[2026-02-09 10:15:23] DECISION\nChose PostgreSQL over MongoDB for relational data requirements.\n\n[2026-02-09 10:45:47] BUGFIX\nFixed race condition in session manager by adding mutex lock.\n\nTotal: 2 observations"
      }
    ]
  }
}
```

### AC5: Observation Retrieval

**GIVEN** Multiple sessions exist with observations
**AND** Session "session-20260209-001" has 3 observations

**WHEN** Claude Code retrieves observations for that session

**THEN** the system SHALL:
1. Return all observations for the specified session
2. Include observation type, timestamp, and content
3. Support pagination for sessions with >100 observations
4. Return within 100ms for <100 observations

**Example Request**:
```json
{
  "jsonrpc": "2.0",
  "id": 5,
  "method": "tools/call",
  "params": {
    "name": "get_observations",
    "arguments": {
      "session_id": "session-20260209-001"
    }
  }
}
```

### AC6: Persistence and Crash Recovery

**GIVEN** A claudemem store with 50 memories
**AND** The daemon is terminated unexpectedly (kill -9)

**WHEN** The daemon is restarted

**THEN** the system SHALL:
1. Recover all 50 memories from WAL
2. Rebuild the in-memory index
3. Maintain data integrity (no corrupted memories)
4. Complete recovery within 5 seconds for stores with <1000 memories
5. Return zero data loss

**Verification Steps**:
1. Store 50 memories
2. Record all memory IDs
3. Force kill daemon: `kill -9 <pid>`
4. Restart daemon
5. Query all stored memory IDs
6. Verify 100% recovery

### AC7: Concurrent Access

**GIVEN** Claude Code is actively using the memory system
**AND** 3 concurrent requests are in flight

**WHEN** Multiple Claude Code sessions access the same store

**THEN** the system SHALL:
1. Handle concurrent writes without data loss
2. Maintain ACID properties for individual memory writes
3. Support at least 10 concurrent connections
4. Return proper error responses for conflicts
5. No deadlocks under normal operation

**Test Scenario**:
- Thread 1: Store memory A
- Thread 2: Store memory B
- Thread 3: Search for "test"
- All operations complete successfully
- Both memories A and B are persisted

### AC8: MCP Protocol Compliance

**GIVEN** Claude Code connects to claudemem MCP server

**WHEN** Claude Code performs MCP handshake

**THEN** the system SHALL:
1. Respond to `initialize` with correct protocol version
2. Advertise all 4 tools in `tools/list`
3. Advertise all 2 resources in `resources/list`
4. Advertise all 4 prompts in `prompts/list`
5. Follow JSON-RPC 2.0 specification exactly
6. Return proper error codes for invalid requests

**Handshake Verification**:
```json
// Request
{
  "jsonrpc": "2.0",
  "id": 0,
  "method": "initialize",
  "params": {
    "protocolVersion": "2025-03-26",
    "capabilities": {},
    "clientInfo": {
      "name": "claude-code",
      "version": "1.0.0"
    }
  }
}

// Response
{
  "jsonrpc": "2.0",
  "id": 0,
  "result": {
    "protocolVersion": "2025-03-26",
    "capabilities": {
      "tools": {},
      "resources": {},
      "prompts": {}
    },
    "serverInfo": {
      "name": "claudemem-mcp",
      "version": "0.1.0"
    }
  }
}
```

### AC9: Error Handling

**GIVEN** The MCP server is running

**WHEN** Claude Code makes various invalid requests

**THEN** the system SHALL return appropriate errors:

| Scenario | Error Code | Error Message |
|----------|------------|---------------|
| Invalid memory ID | -32602 | Invalid params: memory_id not found |
| Malformed JSON | -32700 | Parse error |
| Missing required field | -32602 | Invalid params: missing 'content' |
| Store write failure | -32603 | Internal error: write to WAL failed |
| Resource not found | -32602 | Invalid params: unknown resource URI |

### AC10: Performance Benchmarks

**GIVEN** A store with 1000 memories and 500 observations

**WHEN** Performing various operations

**THEN** the system SHALL meet these performance targets:

| Operation | Target Latency | Max Latency |
|-----------|----------------|-------------|
| Store single memory | 10ms | 50ms |
| Retrieve memory by ID | 5ms | 20ms |
| Search query (10 results) | 50ms | 200ms |
| Timeline query (session) | 20ms | 100ms |
| MCP initialization | 10ms | 50ms |

**Verification Method**:
- Run each operation 100 times
- Measure p50, p95, p99 latencies
- Verify p95 < target latency
- Verify p99 < max latency

## Non-Functional Requirements

### NFR1: Data Integrity
- All writes must be atomic (all-or-nothing)
- WAL must be fsync'd before acknowledging writes
- No silent data corruption allowed
- CRC/checksum validation on reads

### NFR2: Compatibility
- 100% compatible with TypeScript claude-mem data format
- Support reading stores created by TypeScript version
- Maintain backward compatibility with v0.1.0 format

### NFR3: Security
- Validate all user inputs
- Sanitize error messages (no internal paths)
- No code injection via memory content
- Safe handling of malformed JSON

### NFR4: Observability
- Structured logging with tracing IDs
- Metrics for all operations (count, latency)
- Health check endpoint for monitoring
- Debug logging optional via --debug flag

## Edge Cases and Error Conditions

### EC1: Empty Store
**Scenario**: Querying a store with no memories
**Expected**: Return empty result set, no errors

### EC2: Non-Existent Memory ID
**Scenario**: Retrieving memory ID that doesn't exist
**Expected**: Return "not found" error

### EC3: Very Long Content
**Scenario**: Storing memory with 100KB content
**Expected**: Accept and store successfully

### EC4: Special Characters
**Scenario**: Content with unicode, emojis, null bytes
**Expected**: Preserve exact encoding, no data loss

### EC5: Rapid Sequential Writes
**Scenario**: Store 100 memories in <1 second
**Expected**: All 100 persisted, no lost writes

### EC6: Concurrent Same-ID Writes
**Scenario**: Two threads write to same memory ID simultaneously
**Expected**: One wins, one returns conflict error

### EC7: Store Corruption
**Scenario**: WAL file is truncated/corrupted
**Expected**: Detect corruption, return error, don't crash

### EC8: Out of Disk Space
**Scenario**: Disk full during write
**Expected**: Return error, don't corrupt existing data

## Test Data Requirements

### Sample Memories
```json
[
  {
    "id": "mem-001",
    "memory_type": "IMPORTANT",
    "content": "Use Rust for memory storage layer performance",
    "tags": ["architecture", "performance", "rust"],
    "created_at": "2026-02-09T10:00:00Z"
  },
  {
    "id": "mem-002",
    "memory_type": "NORMAL",
    "content": "Authentication flow uses OAuth 2.0 with JWT tokens",
    "tags": ["authentication", "oauth", "jwt"],
    "created_at": "2026-02-09T10:05:00Z"
  },
  {
    "id": "mem-003",
    "memory_type": "IMPORTANT",
    "content": "Database connection pooling max size: 100 connections",
    "tags": ["database", "configuration", "performance"],
    "created_at": "2026-02-09T10:10:00Z"
  }
]
```

### Sample Observations
```json
[
  {
    "id": "obs-001",
    "session_id": "session-20260209-001",
    "timestamp": "2026-02-09T10:15:00Z",
    "observation_type": "decision",
    "content": "Chose PostgreSQL over MongoDB for ACID compliance"
  },
  {
    "id": "obs-002",
    "session_id": "session-20260209-001",
    "timestamp": "2026-02-09T10:20:00Z",
    "observation_type": "bugfix",
    "content": "Fixed race condition in session manager"
  }
]
```

## Out of Scope

This specification does NOT cover:
1. UI components (HTML viewer, web interface)
2. Slash commands (/do, /make-plan) - covered by plugin spec
3. Custom modes (code mode, email-investigation) - covered by plugin spec
4. Migration scripts from TypeScript version - separate specification
5. Deployment automation (Docker, systemd) - covered in DAEMON_SETUP.md
6. Performance benchmarking (Criterion tests) - covered in performance test suite
7. Storage engine internals (WAL format, data segments) - covered in storage tests

## Testing Strategy

### Phase 1: Unit Tests
- Test individual functions in isolation
- Mock external dependencies (file system, network)
- Coverage goal: >90% for core logic

### Phase 2: Integration Tests
- Test MCP protocol end-to-end
- Use real storage backend
- Test all tools/resources/prompts
- Coverage goal: All MCP endpoints

### Phase 3: Contract Tests
- Verify TypeScript vs Rust compatibility
- Test data format compatibility
- Verify API contract compliance
- Test schema versioning

### Phase 4: Property-Based Tests
- Use proptest for Rust
- Test invariants (ID uniqueness, timestamp ordering)
- Test failure scenarios (corruption, concurrent access)

### Phase 5: Manual Claude Code Testing
- Install MCP server in Claude Code
- Perform real workflows (store → search → retrieve)
- Verify user-facing behavior
- Document any UX issues

## Success Metrics

- ✅ All 10 acceptance criteria pass
- ✅ Zero data loss in crash recovery tests
- ✅ All performance benchmarks met
- ✅ 100% MCP protocol compliance
- ✅ All error cases handled gracefully
- ✅ Zero critical bugs remaining
- ✅ Test coverage >85%

## Verification Checklist

Before declaring "verification complete", ensure:

- [ ] All AC1-AC10 tests pass
- [ ] Performance benchmarks meet targets
- [ ] Error handling covers all cases
- [ ] Crash recovery verified 10 times
- [ ] Concurrent access tested with 10 threads
- [ ] MCP handshake successful with Claude Code
- [ ] All 4 tools work from Claude Code
- [ ] All 2 resources work from Claude Code
- [ ] All 4 prompts work from Claude Code
- [ ] Data integrity verified (checksums match)
- [ ] TypeScript compatibility verified
- [ ] Documentation updated with test results
- [ ] No critical Clippy warnings
- [ ] All tests pass (cargo test)

## Sign-Off Criteria

The verification is considered complete when:
1. All acceptance criteria (AC1-AC10) pass automated tests
2. Manual testing with Claude Code confirms end-to-end functionality
3. Performance benchmarks meet specified targets
4. Zero data loss observed in crash recovery tests
5. MCP protocol compliance verified against spec
6. Documentation includes test results and known limitations
