# Hooks Examples

This directory contains example hook implementations and configurations demonstrating various use cases of the hooks system.

## Examples

### 1. Simple Validation Hook (`simple_hook.rs`)

Demonstrates a basic hook that validates input before context assembly.

**Run:**
```bash
cargo run --example simple_hook
```

### 2. Data Enrichment Hook (`enrichment_hook.rs`)

Shows how to enrich context data with timestamps and metadata.

**Run:**
```bash
cargo run --example enrichment_hook
```

### 3. Error Recovery Hook (`error_recovery_hook.rs`)

Demonstrates graceful error handling and fallback behavior.

**Run:**
```bash
cargo run --example error_recovery_hook
```

### 4. Configuration-Based Hooks (`hooks.toml`)

Example configuration file showing multiple hooks with different priorities and types.

**Use:**
```bash
cp hooks.toml ~/.claudemem/hooks.toml
```

## Hook Patterns Demonstrated

1. **Input Validation** - Validate data before processing
2. **Data Enrichment** - Add metadata and timestamps
3. **Conditional Logic** - Execute based on context
4. **Error Handling** - Graceful error recovery
5. **Performance Monitoring** - Track execution metrics
6. **Logging** - Debug and audit logging

## Creating Your Own Hooks

### Step 1: Define Hook Function

```rust
use claudemem_core::hooks::{HookContext, HookResponse};

fn my_hook(context: &HookContext) -> HookResponse {
    // Your logic here
    HookResponse::continue_()
}
```

### Step 2: Register Hook

```rust
use claudemem_core::hooks::{HookRegistry, HookType};

let mut registry = HookRegistry::new();

registry.register(
    "my-hook",
    HookType::BeforeContext,
    "My Hook",
    Some("Description of what it does"),
    100,  // priority
    true, // enabled
    Box::new(my_hook),
)?;
```

### Step 3: Execute Hooks

```rust
use claudemem_core::hooks::HookExecutionEngine;
use std::sync::Arc;

let engine = HookExecutionEngine::new(Arc::new(registry));

let summary = engine.execute_hooks(
    &HookType::BeforeContext,
    "session-123",
    "my-project",
    &serde_json::json!({"key": "value"}),
)?;

println!("Executed {} hooks", summary.executed_count);
```

## Configuration-Based Hooks

For hooks loaded from configuration files, see `hooks.toml` for examples.

## Testing Your Hooks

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

        let response = my_hook(&context);

        assert!(matches!(response, HookResponse::Continue));
    }
}
```

## Best Practices

1. **Keep hooks focused** - Single responsibility per hook
2. **Use priorities wisely** - Higher priority = earlier execution
3. **Handle errors gracefully** - Return appropriate HookResponse
4. **Document your hooks** - Clear descriptions in config
5. **Test thoroughly** - Unit tests for hook logic

## Further Reading

- [Hooks User Guide](../../docs/user/hooks.md)
- [Hooks Developer Guide](../../docs/developer/hooks-internals.md)
