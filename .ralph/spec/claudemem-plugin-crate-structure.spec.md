# Spec: claudemem-plugin Crate Structure

**Status**: Ready for Implementation
**Phase**: 2 - Plugin CLI Wrapper Implementation
**Architecture**: Separate Process (90% confidence)
**Dependencies**: None (foundation crate)

---

## Summary

Create the `claudemem-plugin` CLI crate that implements hook commands for Claude Code plugin integration. The crate provides a command-line interface that Claude Code invokes via hooks.json to manage session lifecycle, observations, and summarization.

**Objective**: Enable Rust claudemem to function as a Claude Code plugin by providing shell-command hooks that integrate with Claude Code's lifecycle events.

---

## Background

Based on Phase 1 research (completed 2026-02-08):

**Claude Code Plugin Architecture:**
- Hooks are shell commands defined in `.claude-plugin/hooks/hooks.json`
- Claude Code executes these hooks at specific lifecycle events
- Hooks must exit quickly (<5s timeout by default)
- Hooks communicate via stdout (structured output) and exit codes (success/failure)

**TypeScript Reference Implementation:**
- Uses Node.js worker process (`../claude-mem/plugin/smart-install.js`)
- Hook types: Setup, SessionStart, PostToolUse, Stop
- Integration pattern: Hook → shell command → Node.js worker → HTTP API → storage

**Rust Implementation Strategy:**
- Create `claudemem-plugin` binary with subcommands for each hook type
- Binary executes hook logic and exits with appropriate status codes
- Reuses existing storage and MCP server infrastructure

---

## Acceptance Criteria

### Given-When-Then

**AC1: Crate Structure Creation**
- **Given** a fresh Rust workspace with existing crates (claudemem-core, claudemem-server, etc.)
- **When** I create the `claudemem-plugin` crate in `crates/claudemem-plugin/`
- **Then** the crate should:
  - Be registered in `Cargo.toml` workspace members
  - Have a binary target named `claudemem-plugin`
  - Depend on `claudemem-core` for storage operations
  - Have a basic CLI structure with subcommands

**AC2: CLI Subcommands**
- **Given** the `claudemem-plugin` crate is built
- **When** I execute `claudemem-plugin --help`
- **Then** I should see:
  ```
  Usage: claudemem-plugin <COMMAND>

  Commands:
        setup        Initialize plugin configuration
        start        Start a new Claude Code session
        observation  Record an observation from tool use
        summarize    Generate session summary
        help         Print this message or the help of the given subcommands

  Options:
        -h, --help     Print help
        -V, --version  Print version
  ```

**AC3: Setup Subcommand**
- **Given** Claude Code executes the Setup hook
- **When** I run `claudemem-plugin setup`
- **Then** the command should:
  - Check if claudemem daemon is running
  - Create default configuration if missing
  - Exit with code 0 on success
  - Exit with code 1 on failure
  - Output status to stdout in JSON format:
    ```json
    {"status": "ok", "message": "Plugin initialized"}
    ```

**AC4: Start Subcommand**
- **Given** Claude Code executes the SessionStart hook with session context
- **When** I run `claudemem-plugin start --session-id <id> --session-file <path>`
- **Then** the command should:
  - Create a new session in the memory store
  - Record session metadata (timestamp, workspace, etc.)
  - Exit with code 0 on success
  - Output session ID to stdout:
    ```json
    {"status": "ok", "session_id": "..."}
    ```

**AC5: Observation Subcommand**
- **Given** Claude Code executes the PostToolUse hook after a tool call
- **When** I run `claudemem-plugin observation --session-id <id> --tool <name> --input <json> --output <json>`
- **Then** the command should:
  - Parse the tool input and output JSON
  - Store observation in the current session
  - Exit with code 0 on success
  - Exit with code 2 on JSON parse errors
  - Output observation ID to stdout:
    ```json
    {"status": "ok", "observation_id": "..."}
    ```

**AC6: Summarize Subcommand**
- **Given** Claude Code executes the Stop hook when session ends
- **When** I run `claudemem-plugin summarize --session-id <id>`
- **Then** the command should:
  - Generate a summary of all observations in the session
  - Store the summary in the memory store
  - Exit with code 0 on success
  - Output summary ID to stdout:
    ```json
    {"status": "ok", "summary_id": "..."}
    ```

**AC7: Error Handling**
- **Given** any subcommand encounters an error
- **When** the command fails
- **Then** it should:
  - Exit with non-zero exit code (1 for general errors, 2 for input errors)
  - Output error message to stderr in JSON format:
    ```json
    {"status": "error", "message": "..."}
    ```
  - Never panic or emit non-JSON output to stdout

**AC8: Daemon Communication**
- **Given** the daemon is not running
- **When** I execute any subcommand (except `setup`)
- **Then** the command should:
  - Attempt to start the daemon automatically
  - Exit with code 1 if daemon fails to start
  - Output error message:
    ```json
    {"status": "error", "message": "Failed to start daemon: ..."}
    ```

---

## Input/Output Examples

### Example 1: Setup Hook
```bash
$ claudemem-plugin setup
{"status":"ok","message":"Plugin initialized","config_path":"/Users/user/.claude-mem/config.toml"}
```

### Example 2: SessionStart Hook
```bash
$ claudemem-plugin start \
    --session-id "session-abc123" \
    --session-file "/Users/user/.claude-code/session.json" \
    --workspace "/Users/user/project"
{"status":"ok","session_id":"session-abc123","created_at":"2026-02-08T12:34:56Z"}
```

### Example 3: PostToolUse Hook
```bash
$ claudemem-plugin observation \
    --session-id "session-abc123" \
    --tool "mcp__serena__read_file" \
    --input '{"relative_path":"src/main.rs"}' \
    --output '{"content":"..."}' \
    --timestamp "2026-02-08T12:35:00Z"
{"status":"ok","observation_id":"obs-xyz789"}
```

### Example 4: Stop Hook
```bash
$ claudemem-plugin summarize --session-id "session-abc123"
{"status":"ok","summary_id":"sum-def456","observations_count":15}
```

### Example 5: Error Case
```bash
$ claudemem-plugin observation --session-id "invalid" --tool "test"
{"status":"error","message":"Session not found: invalid"}  # stderr
$ echo $?
1
```

---

## Data Structures

### CLI Arguments

**Setup Command:**
```rust
struct SetupArgs {
    // No arguments required
    // Optional: --config-path for custom location
}
```

**Start Command:**
```rust
struct StartArgs {
    #[arg(long)]
    session_id: String,  // From Claude Code

    #[arg(long)]
    session_file: PathBuf,  // Claude Code session metadata

    #[arg(long)]
    workspace: PathBuf,  // Current working directory
}
```

**Observation Command:**
```rust
struct ObservationArgs {
    #[arg(long)]
    session_id: String,

    #[arg(long)]
    tool: String,  // Tool name (e.g., "mcp__serena__read_file")

    #[arg(long)]
    input: String,  // JSON string of tool input

    #[arg(long)]
    output: String,  // JSON string of tool output

    #[arg(long)]
    timestamp: Option<String>,  // ISO 8601 timestamp
}
```

**Summarize Command:**
```rust
struct SummarizeArgs {
    #[arg(long)]
    session_id: String,
}
```

### Output Structures

**Success Response:**
```rust
#[derive(Serialize)]
struct SuccessResponse {
    status: String,  // "ok"
    #[serde(flatten)]
    data: serde_json::Value,  // Additional fields
}
```

**Error Response:**
```rust
#[derive(Serialize)]
struct ErrorResponse {
    status: String,  // "error"
    message: String,
}
```

---

## Edge Cases and Error Conditions

### Edge Case 1: Daemon Not Running
**Condition**: Daemon process is not running when subcommand is executed
**Expected Behavior**:
- Attempt to auto-start daemon
- If auto-start fails, exit with code 1
- Output error message to stderr

### Edge Case 2: Invalid Session ID
**Condition**: Session ID doesn't exist in memory store
**Expected Behavior**:
- Exit with code 1
- Output error: "Session not found: {id}"

### Edge Case 3: Malformed JSON Input
**Condition**: Tool input/output JSON is invalid
**Expected Behavior**:
- Exit with code 2 (input error)
- Output error: "Invalid JSON in {field}: {parse_error}"

### Edge Case 4: Concurrent Hook Execution
**Condition**: Multiple hooks execute simultaneously
**Expected Behavior**:
- Each hook execution is independent
- No race conditions in storage operations
- Use proper locking if needed

### Edge Case 5: Timeout During Hook Execution
**Condition**: Hook takes longer than Claude Code timeout (default 5s)
**Expected Behavior**:
- Daemon continues processing asynchronously
- Hook returns success immediately
- Observation is queued for later processing

### Edge Case 6: Missing Configuration
**Condition**: `~/.claude-mem/config.toml` doesn't exist
**Expected Behavior**:
- `setup` command creates default config
- Other commands exit with error
- Error message: "Configuration not found. Run 'claudemem-plugin setup' first"

### Edge Case 7: Storage Corruption
**Condition**: Memory store file is corrupted
**Expected Behavior**:
- Exit with code 1
- Output error: "Storage error: {details}"
- Suggest recovery action

### Edge Case 8: Permission Denied
**Condition**: Cannot write to config directory or store file
**Expected Behavior**:
- Exit with code 1
- Output error: "Permission denied: {path}"
- Suggest checking file permissions

---

## Non-Functional Requirements

### Performance
- **Cold Start**: <100ms to execute and return (excluding daemon startup)
- **Daemon Startup**: <2s to start daemon if not running
- **Memory**: <50MB RSS for binary (excluding daemon)
- **Storage**: Reuse existing daemon HTTP API for all storage operations

### Security
- **Input Validation**: All JSON inputs must be validated before storage
- **Path Sanitization**: All file paths must be validated and canonicalized
- **Privilege Separation**: Run with user privileges only, no root access
- **Secret Handling**: Never log sensitive data (API keys, passwords)

### Reliability
- **Exit Codes**: Always use appropriate exit codes (0=success, 1=error, 2=input error)
- **Error Messages**: All errors output as JSON to stderr
- **Logging**: Use structured logging (INFO/WARN/ERROR levels)
- **No Panics**: Use Result<T, E> throughout, never `unwrap()` or `expect()`

### Compatibility
- **Platforms**: macOS, Linux, Windows (same as existing crates)
- **Rust Version**: 2021 edition, minimum 1.70.0
- ** Claude Code**: Compatible with plugin API version 1.0
- **Storage**: Compatible with existing store.cmem format

### Maintainability
- **Code Organization**: Separate module for each subcommand
- **Testing**: Unit tests for each command with >80% coverage
- **Documentation**: Rust doc comments on all public functions
- **Error Types**: Custom error enums for each command

---

## Implementation Structure

### Directory Layout
```
crates/claudemem-plugin/
├── Cargo.toml
└── src/
    ├── main.rs           // CLI entry point, command routing
    ├── setup.rs          // Setup command implementation
    ├── start.rs          // Start command implementation
    ├── observation.rs    // Observation command implementation
    ├── summarize.rs      // Summarize command implementation
    ├── daemon.rs         // Daemon client (HTTP API)
    └── error.rs          // Error types and handling
```

### Dependencies (Cargo.toml)
```toml
[package]
name = "claudemem-plugin"
version = "0.1.0"
edition = "2021"

[[bin]]
name = "claudemem-plugin"
path = "src/main.rs"

[dependencies]
claudemem-core = { path = "../claudemem-core" }
clap = { version = "4.5", features = ["derive"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
anyhow = "1.0"
tokio = { version = "1.35", features = ["full"] }
reqwest = { version = "0.11", features = ["json"] }

[dev-dependencies]
assert_cmd = "2.0"
predicates = "3.0"
```

---

## Testing Strategy

### Unit Tests
- **CLI Argument Parsing**: Verify all subcommands parse arguments correctly
- **Error Handling**: Test error cases produce correct exit codes and JSON
- **JSON Serialization**: Verify output structures are valid JSON
- **Daemon Client**: Test HTTP API calls with mock server

### Integration Tests
- **Full Hook Flow**: Test setup → start → observation → summarize
- **Daemon Communication**: Test auto-start and error handling
- **Concurrent Execution**: Test simultaneous hook calls
- **Storage Integration**: Verify data persists in memory store

### Manual Testing
- **Claude Code Integration**: Install plugin and test with real Claude Code session
- **Timeout Scenarios**: Test behavior with slow operations
- **Error Recovery**: Test recovery from daemon crashes

---

## Out of Scope

This specification does NOT include:
- **Plugin UI**: HTML viewer or interface extensions (Phase 5)
- **Slash Commands**: Custom `/` commands for Claude Code (Phase 3)
- **Custom Modes**: Behavior mode definitions (Phase 4)
- **MCP Server Changes**: No changes to existing MCP functionality
- **Daemon Features**: No new daemon features beyond existing HTTP API
- **Migration Scripts**: No data migration tools needed (reusing existing storage)

---

## Success Metrics

- ✅ All 8 acceptance criteria pass
- ✅ Unit test coverage >80%
- ✅ Integration tests pass for full hook flow
- ✅ Binary size <5MB (stripped release build)
- ✅ Cold start time <100ms (excluding daemon)
- ✅ No clippy warnings
- ✅ All examples run successfully

---

## Dependencies

**External Dependencies:**
- None (this is a foundational crate)

**Blocked By:**
- None (research phase complete)

**Blocking:**
- task-1770560774-9489: Implement CLI subcommands
- task-1770560790-ccf5: Create plugin directory structure
- task-1770560793-e202: Implement hook command logic
- task-1770560796-fa31: Test basic hook execution
- task-1770560799-bad4: Document plugin installation process

---

## References

- Research Report: `.ralph/agent/research/claude-code-plugin-api-research.md`
- Claude Code Plugin Docs: https://docs.claude.com/en/docs/claude-code/plugins
- TypeScript Reference: `../claude-mem/plugin/smart-install.js`
- Memory: mem-1770560682-666a (Official plugin API existence)
- Memory: mem-1770560684-fd60 (Separate process architecture decision)

---

**Spec Writer**: Ralph (Claude Agent)
**Date**: 2026-02-08
**Status**: ✅ Ready for Implementation
**Next Phase**: Create Plugin Directory Structure
