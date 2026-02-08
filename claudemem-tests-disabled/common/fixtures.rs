// Test fixtures for integration tests

use claudemem_core::{Memory, MemoryType, Observation, ObservationType};

/// Creates a test memory with sample data
pub fn test_memory() -> Memory {
    Memory::new(
        MemoryType::Pattern,
        "Test memory content".to_string(),
        vec!["test".to_string(), "integration".to_string()],
    )
}

/// Creates a test observation with sample data
pub fn test_observation() -> Observation {
    Observation::new(
        "test-session-1".to_string(),
        ObservationType::ToolUse,
        "Test observation content".to_string(),
    )
}

/// Creates multiple test memories
pub fn test_memories(count: usize) -> Vec<Memory> {
    (0..count)
        .map(|i| {
            Memory::new(
                MemoryType::Pattern,
                format!("Test memory content {}", i),
                vec![format!("test-{}", i)],
            )
        })
        .collect()
}

/// Creates multiple test observations
pub fn test_observations(count: usize) -> Vec<Observation> {
    (0..count)
        .map(|i| {
            Observation::new(
                format!("test-session-{}", i),
                ObservationType::ToolUse,
                format!("Test observation content {}", i),
            )
        })
        .collect()
}
