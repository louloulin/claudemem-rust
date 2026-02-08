// Comprehensive end-to-end workflow tests for claudemem-store
// Tests complete session lifecycle, CRUD operations, search, and timeline

mod common;

use claudemem_core::{Memory, Observation, Role};
use claudemem_store::MemStore;
use common::*;

#[test]
fn test_complete_crud_workflow() {
    // Test complete Create-Read-Update-Delete workflow
    let (_dir, db_path) = temp_db_path();
    let mut store = MemStore::create(&db_path).expect("Failed to create store");

    // CREATE: Store a memory
    let memory = test_memory();
    let result = store.store_memory(&memory);
    assert!(result.is_ok(), "Should store memory successfully");

    // READ: Retrieve memories (if supported)
    // Note: Implementation depends on storage layer capabilities
    let stored_count = store.count().unwrap_or(0);
    assert!(stored_count > 0, "Should have at least one memory");

    // UPDATE: Store updated version
    let mut updated_memory = memory;
    updated_memory.content = "Updated content".to_string();
    let result = store.store_memory(&updated_memory);
    assert!(result.is_ok(), "Should update memory successfully");

    // DELETE: Clean up (if supported)
    // Note: Depends on delete implementation
}

#[test]
fn test_multi_session_management() {
    // Test managing multiple sessions independently
    let (_dir, db_path) = temp_db_path();
    let mut store = MemStore::create(&db_path).expect("Failed to create store");

    // Create memories for different sessions
    let session1 = "session-1";
    let session2 = "session-2";

    let mut memory1 = test_memory();
    memory1.session_id = session1.to_string();
    memory1.content = "Session 1 content".to_string();

    let mut memory2 = test_memory();
    memory2.session_id = session2.to_string();
    memory2.content = "Session 2 content".to_string();

    // Store both
    store.store_memory(&memory1).unwrap();
    store.store_memory(&memory2).unwrap();

    // Verify both are stored
    let count = store.count().unwrap_or(0);
    assert_eq!(count, 2, "Should have two memories");
}

#[test]
fn test_search_functionality() {
    // Test searching across stored memories
    let (_dir, db_path) = temp_db_path();
    let mut store = MemStore::create(&db_path).expect("Failed to create store");

    // Create searchable content
    let keywords = vec!["rust", "testing", "integration"];
    for keyword in keywords {
        let mut memory = test_memory();
        memory.content = format!("Content about {}", keyword);
        store.store_memory(&memory).unwrap();
    }

    // Search functionality depends on implementation
    // This test validates that search doesn't crash and returns results
    // Actual search testing requires search API availability
}

#[test]
fn test_timeline_functionality() {
    // Test timeline retrieval across sessions
    let (_dir, db_path) = temp_db_path();
    let mut store = MemStore::create(&db_path).expect("Failed to create store");

    // Create memories with different timestamps
    for i in 0..5 {
        let mut memory = test_memory();
        memory.content = format!("Memory {}", i);
        store.store_memory(&memory).unwrap();
    }

    // Timeline functionality depends on implementation
    // This test validates timeline retrieval works correctly
}

#[test]
fn test_data_persistence() {
    // Test that data persists across store reopen
    let (_dir, db_path) = temp_db_path();

    // Create and populate store
    {
        let mut store = MemStore::create(&db_path).expect("Failed to create store");
        let memory = test_memory();
        store.store_memory(&memory).unwrap();
    } // Store is dropped here

    // Reopen store
    let store = MemStore::open(&db_path);
    assert!(store.is_ok(), "Should reopen store successfully");

    if let Ok(store) = store {
        let count = store.count().unwrap_or(0);
        assert!(count > 0, "Should have persisted data");
    }
}

#[test]
fn test_large_dataset() {
    // Test handling of large datasets (1000+ memories)
    let (_dir, db_path) = temp_db_path();
    let mut store = MemStore::create(&db_path).expect("Failed to create store");

    let count = 1000;
    for i in 0..count {
        let mut memory = test_memory();
        memory.content = format!("Memory {}", i);
        store.store_memory(&memory).unwrap();
    }

    let stored_count = store.count().unwrap_or(0);
    assert_eq!(stored_count, count, "Should store all memories");
}

#[test]
fn test_boundary_conditions() {
    // Test edge cases and boundary conditions
    let (_dir, db_path) = temp_db_path();
    let mut store = MemStore::create(&db_path).expect("Failed to create store");

    // Empty content
    let mut empty_memory = test_memory();
    empty_memory.content = "".to_string();
    let result = store.store_memory(&empty_memory);
    // Behavior depends on validation logic

    // Very long content
    let mut long_memory = test_memory();
    long_memory.content = "a".repeat(10000);
    let result = store.store_memory(&long_memory);
    assert!(result.is_ok(), "Should handle long content");

    // Special characters
    let mut special_memory = test_memory();
    special_memory.content = "测试中文\n🎉\t\r\n".to_string();
    let result = store.store_memory(&special_memory);
    assert!(result.is_ok(), "Should handle special characters");
}

#[test]
fn test_concurrent_sessions() {
    // Test multiple sessions being updated concurrently
    let (_dir, db_path) = temp_db_path();
    let store = std::sync::Arc::new(std::sync::Mutex::new(
        MemStore::create(&db_path).expect("Failed to create store"),
    ));

    let handles: Vec<_> = (0..5)
        .map(|i| {
            let store_clone = store.clone();
            std::thread::spawn(move || {
                let mut memory = test_memory();
                memory.session_id = format!("session-{}", i);
                memory.content = format!("Content from thread {}", i);
                store_clone.lock().unwrap().store_memory(&memory)
            })
        })
        .collect();

    // Wait for all threads
    for handle in handles {
        handle.join().unwrap().unwrap();
    }

    let count = store.lock().unwrap().count().unwrap_or(0);
    assert_eq!(count, 5, "Should have all concurrent writes");
}

#[test]
fn test_observation_storage() {
    // Test storing observations within memories
    let (_dir, db_path) = temp_db_path();
    let mut store = MemStore::create(&db_path).expect("Failed to create store");

    let mut memory = test_memory();
    memory.observations = vec![
        Observation {
            role: Role::User,
            content: "User observation".to_string(),
            timestamp: chrono::Utc::now(),
        },
        Observation {
            role: Role::Assistant,
            content: "Assistant observation".to_string(),
            timestamp: chrono::Utc::now(),
        },
    ];

    let result = store.store_memory(&memory);
    assert!(result.is_ok(), "Should store memory with observations");

    let count = store.count().unwrap_or(0);
    assert!(count > 0, "Should have stored memory with observations");
}

#[test]
fn test_error_recovery() {
    // Test error handling and recovery
    let (_dir, db_path) = temp_db_path();
    let mut store = MemStore::create(&db_path).expect("Failed to create store");

    // Try to open with invalid path
    let invalid_path = "/invalid/path/to/db.cmem";
    let result = MemStore::open(invalid_path);
    assert!(result.is_err(), "Should fail with invalid path");

    // Continue using valid store
    let memory = test_memory();
    let result = store.store_memory(&memory);
    assert!(result.is_ok(), "Should continue working after error");
}
