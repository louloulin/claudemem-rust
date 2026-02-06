//! Data enrichment hook example
//!
//! Demonstrates how to enrich context data with timestamps and metadata.

use claudemem_core::hooks::{
    HookContext, HookExecutionEngine, HookRegistry, HookResponse, HookType,
};
use serde_json::json;
use std::sync::Arc;
use chrono::Utc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Data Enrichment Hook Example ===\n");

    // Create a hook registry
    let mut registry = HookRegistry::new();

    // Hook: Add timestamp to context
    registry.register(
        "add-timestamp",
        HookType::BeforeContext,
        "Add Timestamp",
        Some("Adds current timestamp to context data"),
        100,
        true,
        Box::new(|context: &HookContext| {
            println!("🕐 Adding timestamp...");

            let mut enriched_data = context.data.clone();
            enriched_data.insert(
                "timestamp".to_string(),
                json!(Utc::now().to_rfc3339()),
            );
            enriched_data.insert(
                "timestamp_unix".to_string(),
                json!(Utc::now().timestamp()),
            );

            println!("  ✅ Added timestamp: {}", enriched_data["timestamp"]);

            HookResponse::modified(enriched_data)
        }),
    )?;

    // Hook: Add metadata
    registry.register(
        "add-metadata",
        HookType::BeforeContext,
        "Add Metadata",
        Some("Enriches context with system metadata"),
        90,
        true,
        Box::new(|context: &HookContext| {
            println!("📝 Adding metadata...");

            let mut enriched_data = context.data.clone();
            enriched_data.insert(
                "version".to_string(),
                json!("1.0.0"),
            );
            enriched_data.insert(
                "environment".to_string(),
                json!(std::env::var("ENV").unwrap_or_else(|_| "development".to_string())),
            );
            enriched_data.insert(
                "project".to_string(),
                json!(context.project.clone()),
            );
            enriched_data.insert(
                "session_id".to_string(),
                json!(context.session_id.clone()),
            );

            println!("  ✅ Added metadata for project: {}", context.project);

            HookResponse::modified(enriched_data)
        }),
    )?;

    // Hook: Add user profile
    registry.register(
        "enrich-user-profile",
        HookType::AfterContext,
        "Enrich User Profile",
        Some("Adds user profile information after context assembly"),
        100,
        true,
        Box::new(|context: &HookContext| {
            println!("👤 Enriching user profile...");

            if let Some(user_id) = context.get::<String>("user_id") {
                let mut enriched_data = context.data.clone();

                // Simulate fetching user profile
                enriched_data.insert(
                    "user_tier".to_string(),
                    json!("premium"),
                );
                enriched_data.insert(
                    "user_region".to_string(),
                    json!("us-west"),
                );
                enriched_data.insert(
                    "user_created_at".to_string(),
                    json!("2024-01-01T00:00:00Z"),
                );

                println!("  ✅ Enriched profile for user: {}", user_id);

                return HookResponse::modified(enriched_data);
            }

            println!("  ⚠️  No user_id found, skipping enrichment");
            HookResponse::continue_()
        }),
    )?;

    // Hook: Add analytics tags
    registry.register(
        "add-analytics-tags",
        HookType::AfterContext,
        "Add Analytics Tags",
        Some("Adds tags for analytics and tracking"),
        90,
        true,
        Box::new(|context: &HookContext| {
            println!("🏷️  Adding analytics tags...");

            let mut enriched_data = context.data.clone();

            // Add tags based on context
            let mut tags = vec!["enriched".to_string()];

            if context.data.contains_key("user_id") {
                tags.push("authenticated".to_string());
            }

            if let Some(env) = context.get::<String>("environment") {
                tags.push(format!("env:{}", env));
            }

            enriched_data.insert("tags".to_string(), json!(tags));

            println!("  ✅ Added tags: {:?}", tags);

            HookResponse::modified(enriched_data)
        }),
    )?;

    // Create execution engine
    let engine = HookExecutionEngine::new(Arc::new(registry));

    // Test: Enrich context through lifecycle
    println!("\n--- Test: Enrich Context ---");

    let initial_data = json!({
        "user_id": "user-123",
        "message": "Hello, world!"
    });

    println!("Initial data: {}", initial_data);

    // Execute BeforeContext hooks
    println!("\n📌 BeforeContext Phase:");
    let before_summary = engine.execute_hooks(
        &HookType::BeforeContext,
        "session-789",
        "my-app",
        &initial_data,
    )?;

    println!("Executed {} hooks", before_summary.executed_count);
    println!("Total time: {}ms", before_summary.total_execution_time_ms);

    // Execute AfterContext hooks (with enriched data)
    println!("\n📌 AfterContext Phase:");
    let after_summary = engine.execute_hooks(
        &HookType::AfterContext,
        "session-789",
        "my-app",
        &initial_data, // Would normally use the modified data
    )?;

    println!("Executed {} hooks", after_summary.executed_count);
    println!("Total time: {}ms", after_summary.total_execution_time_ms);

    println!("\n=== Example Complete ===");
    println!("\nKey Takeaways:");
    println!("✅ Hooks can modify context data through the lifecycle");
    println!("✅ Each hook can add specific information");
    println!("✅ Priority controls execution order");
    println!("✅ Data flows from one hook to the next via Modified response");

    Ok(())
}
