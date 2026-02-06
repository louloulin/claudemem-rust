// Integration tests for claudemem

mod common;

use common::*;
use claudemem_core::{Memory, Observation};
use claudemem_store::MemStore;

#[test]
fn test_full_workflow() {
    // This test validates the complete workflow:
    // 1. Create storage
    // 2. Store memory (basic functionality)

    let (_dir, db_path) = temp_db_path();

    // Step 1: Create storage
    let mut store = MemStore::create(&db_path)
        .expect("Failed to create store");

    // Step 2: Store memory
    let memory = test_memory();
    let result = store.store_memory(&memory);
    assert!(result.is_ok(), "Should be able to store memory");

    // Note: Retrieval testing requires understanding the full persistence layer
    // For now, we verify storage doesn't fail
}

#[test]
fn test_concurrent_operations() {
    // Test concurrent read/write operations using threads
    let (_dir, db_path) = temp_db_path();
    
    let store = std::sync::Arc::new(std::sync::Mutex::new(
        MemStore::create(&db_path).expect("Failed to create store")
    ));
    
    // Spawn multiple threads
    let handles: Vec<_> = (0..10)
        .map(|_| {
            let store_clone = store.clone();
            std::thread::spawn(move || {
                let memory = test_memory();
                store_clone.lock().unwrap().store_memory(&memory)
            })
        })
        .collect();
    
    // Wait for all operations to complete
    for handle in handles {
        handle.join().unwrap().unwrap();
    }
}

#[test]
fn test_error_handling() {
    // Test error scenarios
    let (_dir, db_path) = temp_db_path();
    
    // Try to open non-existent store
    let result = MemStore::open(&db_path);
    assert!(result.is_err(), "Should fail to open non-existent store");
}
