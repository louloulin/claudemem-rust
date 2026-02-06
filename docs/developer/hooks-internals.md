# Hooks System - Developer Guide

This guide covers the internal architecture and implementation details of the hooks system for contributors and developers extending the system.

## Architecture Overview

The hooks system is built around several core components:

```
┌─────────────────────────────────────────────────────────┐
│                     HookExecutionEngine                  │
│  - Executes hooks in priority order                      │
│  - Handles responses (Continue, Halt, Modified)          │
│  - Collects execution metrics                            │
└─────────────────────────────────────────────────────────┘
                            │
                            ▼
┌─────────────────────────────────────────────────────────┐
│                      HookRegistry                        │
│  - Stores hooks by type                                  │
│  - Manages hook lifecycle                                │
│  - Provides lookup and enumeration                       │
└─────────────────────────────────────────────────────────┘
                            │
                            ▼
┌─────────────────────────────────────────────────────────┐
│                        Hook                              │
│  - Unique identifier                                     │
│  - Hook type (when it executes)                          │
│  - Hook function (Box<dyn Fn>)                           │
│  - Priority and enabled state                            │
└─────────────────────────────────────────────────────────┘
```

## Core Components

### HookType Enum

Defines when hooks execute during the context building lifecycle:

```rust
pub enum HookType {
    BeforeContext,  // Before context assembly
    AfterContext,   // After context assembly
    BeforeInject,   // Before prompt injection
    AfterInject,    // After prompt injection
    OnError,        // On error occurrence
}
```

**Design Decisions:**
- `#[serde(rename_all = "kebab-case")]` for TOML compatibility
- Copy type for cheap cloning
- Derives Hash for HashMap keys
- Event name mapping for external systems

### HookResponse Enum

Controls execution flow after hook execution:

```rust
pub enum HookResponse {
    Continue,                      // Continue with next hook
    Halt { reason: String },       // Stop execution
    Modified { data: Value },      // Continue with modified data
}
```

**Design Decisions:**
- Flat enum for simplicity (no nested variants)
- JSON serialization for external systems
- Builder methods for ergonomic construction

### HookContext Struct

Provides execution context to hook functions:

```rust
pub struct HookContext {
    pub session_id: String,
    pub project: String,
    pub data: HashMap<String, Value>,
    pub timestamp: DateTime<Utc>,
    pub error: Option<Arc<dyn Error>>,
}
```

**Key Methods:**
- `new()` - Constructor with all fields
- `get()` - Type-safe data retrieval
- `with_error()` - Constructor with error context

**Design Decisions:**
- HashMap for flexible data storage
- Type-safe getter to avoid downcast errors
- Arc for error sharing (thread-safe, cheap clone)
- UTC timestamp for consistent logging

### Hook Struct

Represents a single registered hook:

```rust
pub struct Hook {
    pub id: String,
    pub hook_type: HookType,
    pub name: String,
    pub description: Option<String>,
    pub priority: i32,
    pub enabled: bool,
    pub function: Box<dyn Fn(&HookContext) -> HookResponse + Send + Sync>,
}
```

**Design Decisions:**
- `Box<dyn Fn>` for dynamic function storage
- `Send + Sync` for thread-safe execution
- Priority field for execution ordering
- Enabled flag for runtime control

### HookRegistry

Manages hook lifecycle and lookup:

```rust
pub struct HookRegistry {
    hooks: HashMap<String, Hook>,
}
```

**Key Methods:**
- `register()` - Add new hook with validation
- `unregister()` - Remove hook by ID
- `get_by_type()` - Get all hooks of a type (including disabled)
- `get_enabled_by_type()` - Get only enabled hooks of a type
- `list()` - List all registered hooks
- `clear()` - Remove all hooks

**Design Decisions:**
- HashMap storage for O(1) lookups by ID
- Vec returns for type-based queries (sorted by priority)
- Validation in register() to fail fast
- Returns references to avoid cloning

## Hook Execution Engine

### Execution Flow

```
1. Get hooks of specified type from registry (sorted by priority)
   │
2. For each hook:
   │
3.   Check if enabled
   │     ├─ No → Mark as skipped, continue to next
   │     └─ Yes → Continue
   │
4.   Create HookContext with current session/project/data
   │
5.   Execute hook function with timing
   │     ├─ Success → Record result
   │     └─ Error → Record error, continue (resilient)
   │
6.   Handle HookResponse:
   │     ├─ Continue → Next hook
   │     ├─ Halt → Stop execution, record reason
   │     └─ Modified → Update context data, continue
   │
7. Build summary with all results
```

### HookExecutionEngine

```rust
pub struct HookExecutionEngine {
    registry: Arc<HookRegistry>,
}
```

**Key Methods:**
- `execute_hooks()` - Execute by type with session/project context
- `execute_hooks_with_context()` - Execute with custom context
- `should_continue()` - Quick check if execution should proceed

**Design Decisions:**
- Arc<HookRegistry> for shared ownership across threads
- Resilient execution (continue on individual hook failures)
- Performance metrics collection (execution time)
- Summary aggregation for debugging

### Execution Result Types

```rust
pub struct HookExecutionResult {
    pub hook_id: String,
    pub hook_name: String,
    pub skipped: bool,
    pub response: Option<HookResponse>,
    pub error: Option<HookError>,
    pub execution_time_ms: u64,
}

pub struct HooksExecutionSummary {
    pub hook_type: HookType,
    pub executed_count: usize,
    pub skipped_count: usize,
    pub failed_count: usize,
    pub halted: bool,
    pub halt_reason: Option<String>,
    pub results: Vec<HookExecutionResult>,
    pub total_execution_time_ms: u64,
}
```

**Design Decisions:**
- Detailed per-hook results for debugging
- Aggregated metrics for monitoring
- Halt tracking for early termination
- Timing data for performance analysis

## Configuration System

### HookConfig

Deserializable hook configuration from TOML:

```rust
pub struct HookConfig {
    pub id: String,
    #[serde(rename = "type")]
    pub hook_type: String,
    pub name: String,
    pub description: Option<String>,
    #[serde(default)]
    pub priority: i32,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
}
```

**Design Decisions:**
- Serde deserialization for file loading
- Default values for optional fields
- String type field (converted to HookType)
- `#[serde(rename)]` for reserved keyword compatibility

### HookConfigurationManager

Loads and validates hook configurations:

```rust
pub struct HookConfigurationManager;
```

**Key Methods:**
- `load_from_file()` - Load single TOML file
- `load_from_directory()` - Load all .toml files from directory
- `validate_config()` - Validate configuration
- `register_hooks()` - Register configs into registry

**Validation Rules:**
- Non-empty IDs and names
- Unique IDs within config file
- Priority range: [-1000, 1000]
- Valid hook type names

**Design Decisions:**
- Fail-fast validation (reject invalid configs early)
- Directory loading is resilient (warn on errors, continue)
- Non-TOML files ignored in directories
- Returns loaded configs for caller to register

## Performance Considerations

### Memory

- **Hook functions**: `Box<dyn Fn>` adds heap allocation per hook
- **Context data**: HashMap cloned for each hook execution
- **Registry**: HashMap storage is O(1) lookup, O(n) iteration

**Optimizations:**
- Use Arc<HookRegistry> for shared access
- Clone only when necessary (refs preferred)
- Clear old hooks when reloading

### Execution Time

- **Hook overhead**: Function call + context creation (~1µs per hook)
- **Sorting**: O(n log n) on type-based queries
- **Priority ordering**: Sorted once per type query

**Optimizations:**
- Cache sorted hooks by type (if registry doesn't change)
- Skip disabled hooks early (no context creation)
- Use Instant for high-resolution timing

### Concurrency

- **Thread-safe**: All types are Send + Sync
- **Read-only**: Hook execution doesn't modify registry
- **Write operations**: Registry mutation requires exclusive access

**Future Improvements:**
- Parallel hook execution (if independent)
- Async hook support (for I/O-bound hooks)
- RwLock for concurrent reads

## Testing Strategy

### Unit Tests

Test individual components in isolation:

```rust
#[test]
fn test_hook_type_event_names() {
    assert_eq!(HookType::BeforeContext.event_name(), "before-context");
}

#[test]
fn test_hook_context_get_typed() {
    let context = HookContext::new(
        "session",
        "project",
        HashMap::new(),
        None,
    );
    // Test type-safe retrieval
}
```

### Integration Tests

Test component interactions:

```rust
#[test]
fn test_execution_engine_with_registry() {
    let registry = HookRegistry::new();
    // Register hooks
    // Execute
    // Verify results
}
```

### Property-Based Tests

Test invariants with randomized inputs:

```rust
#[test]
fn test_hook_priority_ordering() {
    // Register hooks with random priorities
    // Verify execution order matches priority
}
```

### Performance Tests

Benchmark critical paths:

```rust
#[bench]
fn bench_hook_execution(b: &mut Bencher) {
    let engine = setup_engine();
    b.iter(|| {
        engine.execute_hooks(/* ... */)
    });
}
```

## Extending the System

### Adding New Hook Types

1. Add variant to `HookType` enum
2. Add event name mapping in `event_name()` method
3. Update documentation (user guide + examples)
4. Add tests for new hook type

```rust
pub enum HookType {
    // Existing types...
    NewHookType,  // Add here
}

impl HookType {
    pub fn event_name(&self) -> &'static str {
        match self {
            // Existing matches...
            Self::NewHookType => "new-hook-type",
        }
    }
}
```

### Custom Hook Functions

Hook functions can be any closure or function matching:

```rust
Fn(&HookContext) -> HookResponse + Send + Sync
```

Examples:
- Closures capturing environment
- Function pointers
- Static methods
- Lambda expressions

### Custom Configuration Formats

To support a new format (e.g., YAML):

1. Add HookConfig variant for format
2. Implement deserialization
3. Add format-specific loader in HookConfigurationManager
4. Add tests for new format

## Debugging

### Logging

Add debug logging to trace execution:

```rust
log::debug!("Executing hook: {}", hook.id);
log::debug!("Hook response: {:?}", response);
```

### Inspection

Use built-in inspection methods:

```rust
// List all registered hooks
let hooks = registry.list();

// Get hooks by type
let before_hooks = registry.get_by_type(&HookType::BeforeContext);

// Check execution summary
println!("Executed: {}", summary.executed_count);
println!("Skipped: {}", summary.skipped_count);
println!("Failed: {}", summary.failed_count);
```

### Common Issues

**Hook not executing:**
- Check enabled flag
- Verify hook type matches
- Check registration succeeded

**Wrong execution order:**
- Verify priority values
- Check sorting logic
- Ensure hooks are same type

**Performance issues:**
- Profile hook execution time
- Check for expensive operations
- Consider disabling debug hooks

## Future Enhancements

### Planned Features

1. **Async Hooks**: Support async hook functions
2. **Parallel Execution**: Execute independent hooks concurrently
3. **Hook Dependencies**: Express dependencies between hooks
4. **Conditional Execution**: More complex activation rules
5. **Hook Metrics**: Built-in metrics collection
6. **Hot Reload**: Reload hooks without restart

### API Stability

The hooks system API is considered **stable** for v0.1.0:
- Core types (HookType, HookResponse, HookContext) are stable
- Hook registration API is stable
- Execution engine API is stable

**May change:**
- Configuration file format (minor versions)
- Hook function signature (major versions only)

## See Also

- [User Guide](../user/hooks.md) - End-user documentation
- [Source Code](../../claudemem-core/src/hooks.rs) - Implementation
- [Tests](../../claudemem-core/src/hooks.rs) - Test examples
