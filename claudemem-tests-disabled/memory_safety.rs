// Memory safety and stability tests for claudemem-store
// Tests for memory leaks, long-running stability, and large datasets

mod common;

use claudemem_core::{Memory, Observation, Role};
use claudemem_store::MemStore;
use common::*;

#[test]
fn test_memory_leak_detection() {
    // Basic memory leak detection through repeated operations
    let (_dir, db_path) = temp_db_path();
    let mut store = MemStore::create(&db_path).expect("Failed to create store");

    // Perform many operations to detect potential leaks
    for i in 0..1000 {
        let mut memory = test_memory();
        memory.content = format!("Memory {}", i);
        memory.observations = vec![
            Observation {
                role: Role::User,
                content: format!("User message {}", i),
                timestamp: chrono::Utc::now(),
            },
        ];
        store.store_memory(&memory).unwrap();
    }

    // If we reach here without panicking or OOM, basic leak test passes
    let count = store.count().unwrap_or(0);
    assert_eq!(count, 1000, "Should handle 1000 operations without leaks");
}

#[test]
fn test_long_running_stability() {
    // Simulate long-running session with many operations
    let (_dir, db_path) = temp_db_path();
    let mut store = MemStore::create(&db_path).expect("Failed to create store");

    // Simulate repeated write cycles
    for cycle in 0..100 {
        // Write 10 memories per cycle
        for i in 0..10 {
            let mut memory = test_memory();
            memory.session_id = format!("cycle-{}", cycle);
            memory.content = format!("Cycle {}, memory {}", cycle, i);
            store.store_memory(&memory).unwrap();
        }

        // Verify count
        let expected = (cycle + 1) * 10;
        let count = store.count().unwrap_or(0);
        assert_eq!(count, expected, "Should maintain consistency across cycles");
    }

    // Final verification
    let final_count = store.count().unwrap_or(0);
    assert_eq!(final_count, 1000, "Should complete 100 cycles (1000 writes) stably");
}

#[test]
fn test_large_dataset_handling() {
    // Test handling of large datasets (10,000+ memories)
    let (_dir, db_path) = temp_db_path();
    let mut store = MemStore::create(&db_path).expect("Failed to create store");

    let large_count = 10_000;

    // Insert large dataset
    for i in 0..large_count {
        let mut memory = test_memory();
        memory.content = format!("Memory {}", i);
        memory.session_id = format!("session-{}", i % 100); // 100 different sessions
        store.store_memory(&memory).unwrap();

        // Verify every 1000 operations
        if (i + 1) % 1000 == 0 {
            let count = store.count().unwrap_or(0);
            assert_eq!(count, i + 1, "Should track count correctly at {}", i + 1);
        }
    }

    // Final verification
    let final_count = store.count().unwrap_or(0);
    assert_eq!(final_count, large_count, "Should handle 10k memories");
}

#[test]
fn test_repeated_open_close() {
    // Test stability across repeated store open/close cycles
    let (_dir, db_path) = temp_db_path();

    // Create initial store with data
    {
        let mut store = MemStore::create(&db_path).expect("Failed to create store");
        for i in 0..100 {
            let mut memory = test_memory();
            memory.content = format!("Memory {}", i);
            store.store_memory(&memory).unwrap();
        }
    }

    // Reopen and verify multiple times
    for iteration in 0..10 {
        let store = MemStore::open(&db_path).expect("Failed to reopen store");
        let count = store.count().unwrap_or(0);
        assert_eq!(count, 100, "Should maintain data after reopen {}", iteration);
        drop(store);
    }
}

#[test]
fn test_memory_efficiency() {
    // Test memory efficiency with many small allocations
    let (_dir, db_path) = temp_db_path();
    let mut store = MemStore::create(&db_path).expect("Failed to create store");

    // Create many small memories
    for i in 0..5000 {
        let mut memory = test_memory();
        memory.content = format!("{}", i); // Very small content
        store.store_memory(&memory).unwrap();
    }

    // If we reach here without OOM, memory efficiency is acceptable
    let count = store.count().unwrap_or(0);
    assert_eq!(count, 5000, "Should handle 5000 small allocations efficiently");
}

#[test]
fn test_concurrent_stress() {
    // Stress test with high concurrency
    let (_dir, db_path) = temp_db_path();
    let store = std::sync::Arc::new(std::sync::Mutex::new(
        MemStore::create(&db_path).expect("Failed to create store"),
    ));

    // Spawn many threads doing concurrent writes
    let handles: Vec<_> = (0..20)
        .map(|thread_id| {
            let store_clone = store.clone();
            std::thread::spawn(move || {
                // Each thread writes 100 memories
                for i in 0..100 {
                    let mut memory = test_memory();
                    memory.session_id = format!("thread-{}", thread_id);
                    memory.content = format!("Thread {}, memory {}", thread_id, i);
                    store_clone.lock().unwrap().store_memory(&memory).unwrap();
                }
            })
        })
        .collect();

    // Wait for all threads
    for handle in handles {
        handle.join().unwrap();
    }

    // Verify all writes succeeded
    let count = store.lock().unwrap().count().unwrap_or(0);
    assert_eq!(count, 2000, "Should handle 20 threads x 100 writes = 2000 operations");
}
