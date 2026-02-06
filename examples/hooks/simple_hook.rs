//! Simple validation hook example
//!
//! Demonstrates a basic hook that validates input before context assembly.

use claudemem_core::hooks::{
    HookContext, HookExecutionEngine, HookRegistry, HookResponse, HookType,
};
use std::sync::Arc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Simple Validation Hook Example ===\n");

    // Create a hook registry
    let mut registry = HookRegistry::new();

    // Register a validation hook
    registry.register(
        "validate-input-size",
        HookType::BeforeContext,
        "Validate Input Size",
        Some("Ensures input doesn't exceed maximum size"),
        100,
        true,
        Box::new(|context: &HookContext| {
            println!("🔍 Executing validation hook...");

            // Get input from context
            if let Some(input) = context.get::<String>("input") {
                let size = input.len();
                println!("  Input size: {} bytes", size);

                // Validate size
                const MAX_SIZE: usize = 10000;
                if size > MAX_SIZE {
                    println!("  ❌ Input too large (max: {} bytes)", MAX_SIZE);
                    return HookResponse::halt(format!(
                        "Input exceeds maximum size: {} > {}",
                        size, MAX_SIZE
                    ));
                }

                println!("  ✅ Input size valid");
            }

            HookResponse::continue_()
        }),
    )?;

    // Register another validation hook
    registry.register(
        "check-required-fields",
        HookType::BeforeContext,
        "Check Required Fields",
        Some("Ensures required fields are present"),
        90, // Lower priority, runs after size check
        true,
        Box::new(|context: &HookContext| {
            println!("🔍 Executing required fields check...");

            let data = &context.data;
            let required_fields = vec!["user_id", "session_id"];

            for field in required_fields {
                if !data.contains_key(field) {
                    println!("  ❌ Missing required field: {}", field);
                    return HookResponse::halt(format!(
                        "Missing required field: {}",
                        field
                    ));
                }
            }

            println!("  ✅ All required fields present");
            HookResponse::continue_()
        }),
    )?;

    // Create execution engine
    let engine = HookExecutionEngine::new(Arc::new(registry));

    // Test case 1: Valid input
    println!("\n--- Test 1: Valid Input ---");
    let valid_data = serde_json::json!({
        "input": "Hello, world!",
        "user_id": "user-123",
        "session_id": "session-456"
    });

    match engine.execute_hooks(
        &HookType::BeforeContext,
        "session-456",
        "example-project",
        &valid_data,
    ) {
        Ok(summary) => {
            println!("✅ Hooks passed");
            println!("   Executed: {}", summary.executed_count);
            println!("   Total time: {}ms", summary.total_execution_time_ms);
        }
        Err(e) => {
            println!("❌ Error: {}", e);
        }
    }

    // Test case 2: Input too large
    println!("\n--- Test 2: Input Too Large ---");
    let large_input = "x".repeat(20000);
    let large_data = serde_json::json!({
        "input": large_input,
        "user_id": "user-123",
        "session_id": "session-456"
    });

    match engine.execute_hooks(
        &HookType::BeforeContext,
        "session-456",
        "example-project",
        &large_data,
    ) {
        Ok(summary) => {
            if summary.halted {
                println!("⚠️  Execution halted");
                println!("   Reason: {}", summary.halt_reason.unwrap_or_default());
            } else {
                println!("✅ Hooks passed");
            }
        }
        Err(e) => {
            println!("❌ Error: {}", e);
        }
    }

    // Test case 3: Missing required field
    println!("\n--- Test 3: Missing Required Field ---");
    let incomplete_data = serde_json::json!({
        "input": "Hello, world!",
        "user_id": "user-123"
        // Missing session_id
    });

    match engine.execute_hooks(
        &HookType::BeforeContext,
        "session-456",
        "example-project",
        &incomplete_data,
    ) {
        Ok(summary) => {
            if summary.halted {
                println!("⚠️  Execution halted");
                println!("   Reason: {}", summary.halt_reason.unwrap_or_default());
            } else {
                println!("✅ Hooks passed");
            }
        }
        Err(e) => {
            println!("❌ Error: {}", e);
        }
    }

    println!("\n=== Example Complete ===");
    Ok(())
}
