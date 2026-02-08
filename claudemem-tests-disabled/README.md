# Integration Test Suite

This directory contains integration tests for the claudemem project.

## Structure

```
tests/
├── common/           # Shared test utilities
│   ├── fixtures.rs   # Test data fixtures
│   ├── helpers.rs    # Helper functions
│   └── mod.rs        # Module exports
├── integration_tests.rs  # Main integration test suite
└── README.md         # This file
```

## Running Tests

### Run all tests:
```bash
cargo test
```

### Run integration tests only:
```bash
cargo test --test integration_tests
```

### Run with output:
```bash
cargo test -- --nocapture
```

### Run specific test:
```bash
cargo test test_full_workflow
```

## Fixtures

The `common/fixtures` module provides pre-built test data:

- `test_memory()` - Creates a sample Memory
- `test_observation()` - Creates a sample Observation
- `test_session()` - Creates a sample Session
- `test_event()` - Creates a sample Event
- `test_memories(count)` - Creates multiple Memories
- `test_observations(count)` - Creates multiple Observations

## Helpers

The `common/helpers` module provides utility functions:

- `temp_dir()` - Creates a temporary directory
- `temp_db_path()` - Creates a temporary database path
- `assert_approx_eq()` - Float comparison with tolerance
- `measure_time()` - Measures function execution time
- `assert_performance()` - Asserts performance thresholds
- `format_bytes()` - Formats bytes for display
- `memory_usage()` - Gets current memory usage

## Writing New Tests

1. Add your test to `integration_tests.rs` or create a new test file
2. Use fixtures from `common::fixtures::*`
3. Use helpers from `common::helpers::*`
4. Ensure tests are isolated (use temp directories)
5. Make tests async if needed with `#[tokio::test]`

## Performance Targets

- Startup time: <100ms
- Memory usage: <50MB baseline
- Write throughput: >1000 ops/s
- Search latency: <100ms
