# Hooks System

The hooks system allows you to intercept and modify behavior at specific points during the context building lifecycle.

## Overview

Hooks are functions that execute at predefined points during the context building process. They enable you to:

- Validate and modify context before it's assembled
- Transform context after assembly
- Intercept and modify content before injection into prompts
- Handle errors gracefully
- Extend functionality without modifying core code

## Hook Types

Hooks execute at specific points in the context building lifecycle:

| Hook Type | Description | Use Cases |
|-----------|-------------|-----------|
| `BeforeContext` | Before context assembly begins | Validate inputs, preload data, set up environment |
| `AfterContext` | After context assembly completes | Summarize context, prune old observations, validate output |
| `BeforeInject` | Before context is injected into prompt | Format context, add metadata, apply transformations |
| `AfterInject` | After context is injected into prompt | Log injections, track usage, update metrics |
| `OnError` | When an error occurs during context building | Log errors, send alerts, provide fallbacks |

## Configuration

Hooks are configured using TOML files. By default, the system looks for `.claudemem/hooks.toml`.

### Example Configuration

```toml
# .claudemem/hooks.toml

[[hooks]]
id = "validate-input"
type = "before-context"
name = "Validate Input"
description = "Validates user input before context assembly"
priority = 100
enabled = true

[[hooks]]
id = "summarize-context"
type = "after-context"
name = "Summarize Context"
description = "Summarizes context if it exceeds token limit"
priority = 50
enabled = true

[[hooks]]
id = "format-context"
type = "before-inject"
name = "Format Context"
description = "Formats context for LLM consumption"
priority = 75
enabled = true

[[hooks]]
id = "log-injection"
type = "after-inject"
name = "Log Injection"
description = "Logs context injections for debugging"
priority = 10
enabled = false

[[hooks]]
id = "handle-errors"
type = "on-error"
name = "Handle Errors"
description = "Gracefully handles context building errors"
priority = 200
enabled = true
```

### Configuration Fields

| Field | Type | Required | Default | Description |
|-------|------|----------|---------|-------------|
| `id` | string | Yes | - | Unique identifier for the hook |
| `type` | string | Yes | - | Hook type (see Hook Types table) |
| `name` | string | Yes | - | Human-readable name |
| `description` | string | No | - | Description of what the hook does |
| `priority` | integer | No | 0 | Execution order (higher = earlier) |
| `enabled` | boolean | No | true | Whether the hook is active |

## Usage

### Programmatic Usage

```rust
use claudemem_core::hooks::{
    HookRegistry, HookExecutionEngine, HookType, HookResponse, HookContext
};
use std::sync::Arc;

// Create a hook registry
let mut registry = HookRegistry::new();

// Register a hook programmatically
registry.register(
    "my-hook",
    HookType::BeforeContext,
    "My Hook",
    Some("Does something before context"),
    100,
    true,
    Box::new(|context: &HookContext| {
        // Your hook logic here
        println!("Hook executed with data: {:?}", context.data);

        // Return a response
        HookResponse::continue_()
    }),
).unwrap();

// Execute hooks
let engine = HookExecutionEngine::new(Arc::new(registry));
let summary = engine.execute_hooks(
    &HookType::BeforeContext,
    "session-123",
    "my-project",
    &serde_json::json!({"key": "value"}),
).unwrap();

println!("Executed {} hooks", summary.executed_count);
```

### Hook Responses

Hooks can control execution flow by returning different responses:

```rust
use claudemem_core::hooks::HookResponse;

// Continue with normal execution
let response = HookResponse::continue_();

// Stop execution with a reason
let response = HookResponse::halt("Context validation failed");

// Continue with modified data
let response = HookResponse::modified(serde_json::json!({
    "new_key": "new_value"
}));
```

### Accessing Hook Context

Hooks receive context about the current operation:

```rust
Box::new(|context: &HookContext| {
    // Access basic context
    let session_id = &context.session_id;
    let project = &context.project;

    // Access typed data
    if let Some(value) = context.get::<String>("input") {
        println!("Input value: {}", value);
    }

    // Access error if this is an error hook
    if let Some(error) = &context.error {
        eprintln!("Error occurred: {}", error);
    }

    HookResponse::continue_()
})
```

## Best Practices

### 1. Hook Priorities

Set priorities strategically:

```toml
# High priority - validate early
[[hooks]]
id = "validate-input"
type = "before-context"
priority = 1000  # Runs first

# Medium priority - normal processing
[[hooks]]
id = "enrich-context"
type = "after-context"
priority = 100

# Low priority - logging/metrics
[[hooks]]
id = "log-metrics"
type = "after-inject"
priority = 10  # Runs last
```

### 2. Error Handling

Hooks should be resilient:

```rust
Box::new(|context: &HookContext| {
    // Use Result for operations that can fail
    match perform_validation(context) {
        Ok(_) => HookResponse::continue_(),
        Err(e) => {
            eprintln!("Validation error: {}", e);
            // Decide whether to halt or continue
            HookResponse::halt(format!("Validation failed: {}", e))
        }
    }
})
```

### 3. Hook Granularity

Keep hooks focused on a single responsibility:

```toml
# Good - focused, single-purpose hooks
[[hooks]]
id = "validate-schema"
type = "before-context"
description = "Validates JSON schema"

[[hooks]]
id = "sanitize-input"
type = "before-context"
description = "Sanitizes user input"

# Avoid - monolithic hook doing everything
[[hooks]]
id = "do-everything"
type = "before-context"
description = "Validates, sanitizes, transforms, and logs"
```

### 4. Performance Considerations

- Keep hooks fast - they execute on every context build
- Avoid expensive I/O operations in high-priority hooks
- Use caching where appropriate
- Consider disabling debug hooks in production

```toml
# Disable debug hooks in production
[[hooks]]
id = "debug-logging"
type = "after-inject"
enabled = false  # Disable in production
```

### 5. Testing Hooks

Test hooks independently:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_my_hook() {
        let context = HookContext::new(
            "test-session",
            "test-project",
            serde_json::json!({"test": "data"}),
            None,
        );

        let response = my_hook_function(&context);

        assert!(matches!(response, HookResponse::Continue));
    }
}
```

## Common Patterns

### Pattern 1: Data Validation

```rust
Box::new(|context: &HookContext| {
    if let Some(input) = context.get::<String>("input") {
        if input.len() > 10000 {
            return HookResponse::halt("Input too large");
        }
    }
    HookResponse::continue_()
})
```

### Pattern 2: Data Enrichment

```rust
Box::new(|context: &HookContext| {
    let mut data = context.data.clone();
    data["timestamp"] = serde_json::json!(Utc::now().to_rfc3339());
    data["version"] = serde_json::json!("1.0.0");

    HookResponse::modified(data)
})
```

### Pattern 3: Conditional Execution

```rust
Box::new(|context: &HookContext| {
    if context.project == "production" {
        // Production-specific logic
        apply_production_rules(context)
    } else {
        // Development logic
        apply_development_rules(context)
    }
    HookResponse::continue_()
})
```

### Pattern 4: Error Recovery

```rust
Box::new(|context: &HookContext| {
    if let Some(error) = &context.error {
        // Log the error
        eprintln!("Context build error: {}", error);

        // Provide fallback data
        let fallback = serde_json::json!({
            "fallback": true,
            "error": error.to_string()
        });

        return HookResponse::modified(fallback);
    }

    HookResponse::continue_()
})
```

## Troubleshooting

### Hooks Not Executing

1. Check if hooks are enabled: `enabled = true`
2. Verify hook type matches the lifecycle event
3. Check for syntax errors in configuration
4. Ensure configuration file is in the correct location

### Hooks Executing in Wrong Order

1. Verify priority values (higher = earlier)
2. Check that hooks are of the same type
3. Review hook execution summary logs

### Hook Causing Performance Issues

1. Profile hook execution time
2. Check for expensive operations in hooks
3. Consider disabling non-essential hooks
4. Use async operations for I/O-bound tasks

## See Also

- [Developer Guide](../developer/hooks-internals.md) - Internal architecture
- [Configuration Guide](configuration.md) - Overall system configuration
- [Examples](https://github.com/yourusername/claudemem-rust/tree/main/examples/hooks) - Code examples
