//! Error recovery hook example
//!
//! Demonstrates graceful error handling and fallback behavior.

use claudemem_core::hooks::{
    HookContext, HookExecutionEngine, HookRegistry, HookResponse, HookType,
};
use serde_json::json;
use std::sync::Arc;

// Simulated error type
#[derive(Debug)]
enum SimulatedError {
    DatabaseUnavailable,
    ExternalServiceTimeout,
    InvalidDataFormat(String),
}

impl std::fmt::Display for SimulatedError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SimulatedError::DatabaseUnavailable => write!(f, "Database unavailable"),
            SimulatedError::ExternalServiceTimeout => {
                write!(f, "External service timeout")
            }
            SimulatedError::InvalidDataFormat(msg) => {
                write!(f, "Invalid data format: {}", msg)
            }
        }
    }
}

impl std::error::Error for SimulatedError {}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Error Recovery Hook Example ===\n");

    // Create a hook registry
    let mut registry = HookRegistry::new();

    // Hook: Catch errors and provide fallbacks
    registry.register(
        "error-handler",
        HookType::OnError,
        "Error Handler",
        Some("Catches errors and provides fallback data"),
        200,
        true,
        Box::new(|context: &HookContext| {
            if let Some(error) = &context.error {
                println!("🚨 Error detected: {}", error);

                let error_msg = error.to_string().to_lowercase();

                // Provide fallback based on error type
                let fallback_data = if error_msg.contains("database") {
                    println!("  📦 Providing database fallback");
                    json!({
                        "fallback": true,
                        "source": "cache",
                        "data": [],
                        "message": "Using cached data due to database error"
                    })
                } else if error_msg.contains("timeout") {
                    println!("  📦 Providing timeout fallback");
                    json!({
                        "fallback": true,
                        "source": "local",
                        "data": {"status": "pending"},
                        "message": "Request pending, will retry"
                    })
                } else {
                    println!("  📦 Providing generic fallback");
                    json!({
                        "fallback": true,
                        "error": error.to_string(),
                        "message": "An error occurred, using fallback"
                    })
                };

                return HookResponse::modified(fallback_data);
            }

            println!("✅ No error, continuing normally");
            HookResponse::continue_()
        }),
    )?;

    // Hook: Log errors for monitoring
    registry.register(
        "error-logger",
        HookType::OnError,
        "Error Logger",
        Some("Logs errors to monitoring system"),
        150,
        true,
        Box::new(|context: &HookContext| {
            if let Some(error) = &context.error {
                println!("📊 Logging error to monitoring system:");
                println!("  Error: {}", error);
                println!("  Session: {}", context.session_id);
                println!("  Project: {}", context.project);
                println!("  Timestamp: {}", context.timestamp);
            }

            // Always continue after logging
            HookResponse::continue_()
        }),
    )?;

    // Hook: Validate data before processing
    registry.register(
        "validate-data",
        HookType::BeforeContext,
        "Validate Data",
        Some("Validates data format before processing"),
        100,
        true,
        Box::new(|context: &HookContext| {
            println!("🔍 Validating data format...");

            // Simulate validation that might fail
            if let Some(data_type) = context.get::<String>("data_type") {
                if data_type == "invalid" {
                    println!("  ❌ Invalid data type detected");
                    return HookResponse::halt(
                        SimulatedError::InvalidDataFormat(
                            "Unknown data type: invalid".to_string()
                        ).to_string()
                    );
                }
            }

            println!("  ✅ Data format valid");
            HookResponse::continue_()
        }),
    )?;

    // Create execution engine
    let engine = HookExecutionEngine::new(Arc::new(registry));

    // Test 1: Normal execution (no error)
    println!("--- Test 1: Normal Execution ---");
    let normal_data = json!({
        "data_type": "valid",
        "message": "Hello"
    });

    match engine.execute_hooks(
        &HookType::BeforeContext,
        "session-1",
        "test-project",
        &normal_data,
    ) {
        Ok(summary) => {
            println!("Result: ✅ Success");
            println!("Executed: {} hooks\n", summary.executed_count);
        }
        Err(e) => {
            println!("Result: ❌ Error: {}\n", e);
        }
    }

    // Test 2: Validation error (triggers OnError hooks)
    println!("--- Test 2: Validation Error ---");
    let invalid_data = json!({
        "data_type": "invalid",
        "message": "Bad data"
    });

    match engine.execute_hooks(
        &HookType::BeforeContext,
        "session-2",
        "test-project",
        &invalid_data,
    ) {
        Ok(summary) => {
            println!("Result: ✅ Handled gracefully");
            println!("Executed: {} hooks", summary.executed_count);
            if summary.halted {
                println!("Halted: {}", summary.halt_reason.unwrap_or_default());
            }
        }
        Err(e) => {
            println!("Result: ❌ Unhandled error: {}\n", e);
        }
    }

    // Test 3: Simulated error with OnError hooks
    println!("\n--- Test 3: Error Recovery ---");

    // Create a context with an error
    let error_context = HookContext::with_error(
        "session-3",
        "test-project",
        json!({"operation": "query"}),
        SimulatedError::DatabaseUnavailable.into(),
    );

    match engine.execute_hooks_with_context(
        &HookType::OnError,
        &error_context,
    ) {
        Ok(summary) => {
            println!("Result: ✅ Error recovered");
            println!("Executed: {} hooks", summary.executed_count);

            // Check if any hook provided fallback data
            for result in &summary.results {
                if let Some(HookResponse::Modified { data }) = &result.response {
                    println!("Fallback data: {}", data);
                }
            }
        }
        Err(e) => {
            println!("Result: ❌ Error: {}", e);
        }
    }

    println!("\n=== Example Complete ===");
    println!("\nKey Takeaways:");
    println!("✅ OnError hooks catch and handle errors gracefully");
    println!("✅ Can provide fallback data when operations fail");
    println!("✅ Multiple hooks can respond to the same error");
    println!("✅ Hooks can log errors for monitoring and debugging");
    println!("✅ Priority determines which error handler runs first");

    Ok(())
}
