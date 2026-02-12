# Enhanced Observation Capture

## Overview

The enhanced observation capture system provides rich, structured recording of Claude Code events with:

- **Complete Tool Call Recording**: Parameters, results, timing, status
- **Automatic Context Capture**: File paths, line numbers, git info
- **Performance Metrics**: Tokens, costs, API latency, memory usage
- **Builder Pattern**: Fluent API for easy construction
- **Factory Methods**: Quick creation of common observation types

## Quick Start

### Basic Usage

```rust
use claudemem_core::{ObservationBuilder, ObservationType};

// Simple observation
let observation = ObservationBuilder::new(
    "sess-123".to_string(),
    ObservationType::UserMessage,
    "Hello Claude".to_string(),
)
.with_metadata("source", "cli")
.with_tag("greeting")
.build();
```

### Tool Call Capture

```rust
use claudemem_core::{ObservationFactory, ToolCall, ToolStatus};

// Using factory method
let observation = ObservationFactory::tool_call(
    "sess-123".to_string(),
    "Read".to_string(),
    serde_json::json!({
        "file": "src/main.rs"
    }),
    "Reading main.rs".to_string(),
)
.with_context(ObservationContext {
    file_path: Some("src/main.rs".to_string()),
    ..Default::default()
})
.build();
```

### Tool Result with Timing

```rust
use claudemem_core::{ToolResult, TimingInfo};
use std::time::Duration;

let start = Utc::now();
// ... execute tool ...
let timing = TimingInfo::from_start(start);

let observation = ObservationFactory::tool_result(
    "sess-123".to_string(),
    "Read".to_string(),
    serde_json::json!({
        "content": "file contents..."
    }),
    true,  // success
    None,  // error
)
.with_metadata("duration_ms", timing.duration_ms.to_string())
.build();
```

### Performance Metrics

```rust
use claudemem_core::{PerformanceMetrics, TokenCount};

let observation = ObservationFactory::assistant_message(
    "sess-123".to_string(),
    "Here's the answer...".to_string(),
)
.with_performance(PerformanceMetrics {
    tokens: Some(TokenCount::new(100, 50)),
    cost: Some(0.0015),
    api_latency_ms: Some(850),
    memory_bytes: Some(1024 * 1024),
    custom: HashMap::new(),
})
.build();
```

## API Reference

### ObservationBuilder

Builder for creating observations with rich metadata.

#### Methods

- `new(session_id, observation_type, content)` - Create new builder
- `with_metadata(key, value)` - Add metadata entry
- `with_metadata_map(map)` - Add multiple metadata entries
- `with_tag(tag)` - Add tag
- `with_tool_call(tool_call)` - Set tool call details
- `with_context(context)` - Set context information
- `with_performance(performance)` - Set performance metrics
- `with_parent(parent_id)` - Set parent observation ID
- `build()` - Build the observation

### ObservationFactory

Factory methods for common observation types.

#### Methods

- `tool_call(session_id, tool_name, parameters, content)` - Create tool call
- `tool_result(session_id, tool_name, result, success, error)` - Create tool result
- `user_message(session_id, content)` - Create user message
- `assistant_message(session_id, content)` - Create assistant message

### ToolCall

Complete tool call recording.

```rust
pub struct ToolCall {
    pub name: String,              // Tool name
    pub parameters: Value,         // Tool parameters (JSON)
    pub result: Option<ToolResult>, // Tool result (if completed)
    pub timing: Option<TimingInfo>, // Execution timing
    pub status: ToolStatus,        // Execution status
}
```

### ToolStatus

```rust
pub enum ToolStatus {
    Pending,    // Tool is pending
    Running,    // Tool is running
    Completed,  // Tool completed successfully
    Failed,     // Tool failed
    Cancelled,  // Tool was cancelled
}
```

### ObservationContext

Context information for observations.

```rust
pub struct ObservationContext {
    pub working_directory: Option<String>,
    pub file_path: Option<String>,
    pub line_number: Option<u32>,
    pub function_name: Option<String>,
    pub environment: HashMap<String, String>,
    pub git_branch: Option<String>,
    pub git_commit: Option<String>,
}
```

### PerformanceMetrics

Performance metrics for observations.

```rust
pub struct PerformanceMetrics {
    pub tokens: Option<TokenCount>,
    pub cost: Option<f64>,
    pub api_latency_ms: Option<u64>,
    pub memory_bytes: Option<u64>,
    pub custom: HashMap<String, f64>,
}
```

### TokenCount

```rust
pub struct TokenCount {
    pub input: u64,
    pub output: u64,
    pub total: u64,
}
```

## Metadata Schema

### Base Metadata

All observations have these base fields:

| Field | Type | Description |
|-------|------|-------------|
| `id` | String | Unique ID (obs-{uuid}) |
| `timestamp` | DateTime | When observation occurred |
| `session_id` | String | Parent session ID |
| `observation_type` | Enum | Type of observation |
| `content` | String | Primary content |
| `metadata` | HashMap | Flexible key-value pairs |
| `tags` | Vec<String> | Categorization tags |

### Tool Call Metadata

When `tool_call` is set, these metadata fields are added:

| Field | Example | Description |
|-------|---------|-------------|
| `tool_name` | `"Read"` | Name of the tool |
| `tool_status` | `"Completed"` | Tool status |
| `duration_ms` | `"150"` | Execution time |
| `tool_call` | `{...}` | Full tool call JSON |

### Context Metadata

When `context` is set:

| Field | Example | Description |
|-------|---------|-------------|
| `working_directory` | `"/home/user"` | Current directory |
| `file_path` | `"src/main.rs"` | Related file |
| `line_number` | `"42"` | Line number |
| `function_name` | `"main"` | Function name |
| `git_branch` | `"main"` | Git branch |
| `git_commit` | `"abc123"` | Git commit hash |
| `context` | `{...}` | Full context JSON |

### Performance Metadata

When `performance` is set:

| Field | Example | Description |
|-------|---------|-------------|
| `tokens_input` | `"100"` | Input tokens |
| `tokens_output` | `"50"` | Output tokens |
| `tokens_total` | `"150"` | Total tokens |
| `cost_usd` | `"0.001500"` | Cost in dollars |
| `api_latency_ms` | `"850"` | API latency |
| `memory_bytes` | `"1048576"` | Memory usage |
| `performance` | `{...}` | Full performance JSON |

## Use Cases

### 1. File Read Operation

```rust
let start = Utc::now();
let content = std::fs::read_to_string("src/main.rs")?;

let observation = ObservationFactory::tool_result(
    session_id,
    "Read".to_string(),
    serde_json::json!({
        "path": "src/main.rs",
        "content": content,
        "lines": content.lines().count()
    }),
    true,
    None,
)
.with_context(ObservationContext {
    file_path: Some("src/main.rs".to_string()),
    ..Default::default()
})
.with_metadata("duration_ms", TimingInfo::from_start(start).duration_ms.to_string())
.build();
```

### 2. File Edit Operation

```rust
let observation = ObservationFactory::tool_call(
    session_id,
    "Edit".to_string(),
    serde_json::json!({
        "file": "src/main.rs",
        "old_string": "fn main() {",
        "new_string": "fn main() -> Result<()> {"
    }),
    "Editing main.rs".to_string(),
)
.with_context(ObservationContext {
    file_path: Some("src/main.rs".to_string()),
    line_number: Some(10),
    ..Default::default()
})
.with_tag("edit")
.with_tag("refactor")
.build();
```

### 3. Bash Command Execution

```rust
let start = Utc::now();
let output = std::process::Command::new("cargo")
    .args(&["test"])
    .output()?;

let observation = ObservationFactory::tool_result(
    session_id,
    "Bash".to_string(),
    serde_json::json!({
        "command": "cargo test",
        "exit_code": output.status.code(),
        "stdout": String::from_utf8_lossy(&output.stdout),
        "stderr": String::from_utf8_lossy(&output.stderr)
    }),
    output.status.success(),
    if !output.status.success() {
        Some(String::from_utf8_lossy(&output.stderr).to_string())
    } else {
        None
    },
)
.with_performance(PerformanceMetrics {
    api_latency_ms: Some(TimingInfo::from_start(start).duration_ms),
    ..Default::default()
})
.with_tag("test")
.build();
```

### 4. API Call with Metrics

```rust
let start = Utc::now();

// Make API call...
let (response, tokens) = call_api().await?;

let observation = ObservationFactory::assistant_message(
    session_id,
    response.content,
)
.with_performance(PerformanceMetrics {
    tokens: Some(tokens),
    cost: Some(calculate_cost(&tokens)),
    api_latency_ms: Some(TimingInfo::from_start(start).duration_ms),
    ..Default::default()
})
.with_tag("api_call")
.with_metadata("model", "claude-3-opus")
.build();
```

## Best Practices

1. **Always use factory methods** for common types
2. **Add timing information** for tool calls
3. **Include context** when working with files
4. **Track performance metrics** for API calls
5. **Use tags** for categorization
6. **Set parent IDs** for observation hierarchies

## Testing

```bash
# Run tests
cargo test --package claudemem-core --lib observation_capture

# Expected output
running 15 tests
test test_observation_builder_basic ... ok
test test_observation_builder_with_context ... ok
test test_observation_builder_with_performance ... ok
test test_observation_builder_with_tool_call ... ok
test test_observation_factory_tool_call ... ok
test test_observation_factory_tool_result ... ok
test test_observation_factory_user_message ... ok
test test_observation_factory_assistant_message ... ok
...

test result: ok. 15 passed; 0 failed
```

## Migration from Basic Observations

### Before

```rust
let mut observation = Observation::new(
    session_id,
    ObservationType::ToolCall,
    "Reading file".to_string(),
);
observation.metadata.insert("tool".to_string(), "Read".to_string());
```

### After

```rust
let observation = ObservationFactory::tool_call(
    session_id,
    "Read".to_string(),
    serde_json::json!({"file": "test.rs"}),
    "Reading file".to_string(),
)
.with_context(ObservationContext {
    file_path: Some("test.rs".to_string()),
    ..Default::default()
})
.build();
```
