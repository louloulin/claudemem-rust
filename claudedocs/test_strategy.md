# Claude-Mem Rust Migration - Test Strategy

**Author**: Migration Planner Hat
**Date**: 2026-02-05
**Status**: Phase 0 Complete
**Purpose**: Define comprehensive testing approach for all migration phases

---

## Testing Philosophy

### Principles

1. **Test Early, Test Often**
   - Write tests alongside code (TDD where practical)
   - Run tests continuously (CI/CD)
   - Never commit failing tests

2. **Test at the Right Level**
   - Unit tests for individual functions
   - Integration tests for modules
   - End-to-end tests for workflows
   - Performance tests for critical paths

3. **Measure Everything**
   - Code coverage (>80% target)
   - Performance benchmarks
   - Mutation testing (where feasible)
   - Fuzz testing for parsing

4. **Test Real Scenarios**
   - Test with real data (10K+ observations)
   - Test with real Claude Code workflows
   - Test edge cases and failure modes
   - Test with actual users (beta testing)

---

## Coverage Targets

### Overall Target: **>80%**

**By Crate:**
- claudemem-core: >90% (foundational, critical)
- claudemem-store: >85% (complex, error-prone)
- claudemem-hats: >80% (orchestration)
- claudemem-ffi: >80% (boundary layer)
- claudemem-api: >75% (HTTP layer, integration-heavy)

### Critical Path Coverage: **100%**

Any function on the critical path must have 100% coverage:
- Header codec (read/write)
- WAL operations (append, checkpoint, replay)
- Hybrid search (RRF algorithm)
- FFI functions (all exported functions)
- Data migration (all schema mappings)

---

## Phase 2: Storage Layer Testing

### Unit Tests

#### Header Codec (`src/io/header.rs`)

**Test Cases:**
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_header_creation() {
        let header = Header::new();
        assert_eq!(header.magic, *b"CMEM");
    }

    #[test]
    fn test_header_serialization() {
        let header = Header::new();
        let bytes = header.to_bytes();
        assert_eq!(bytes.len(), 4096); // 4KB
    }

    #[test]
    fn test_header_deserialization() {
        let header1 = Header::new();
        let bytes = header1.to_bytes();
        let header2 = Header::from_bytes(&bytes).unwrap();
        assert_eq!(header1, header2);
    }

    #[test]
    fn test_magic_number_validation() {
        let mut bytes = [0u8; 4096];
        bytes[0..4].copy_from_slice(b"WRNG");
        let result = Header::from_bytes(&bytes);
        assert!(result.is_err());
    }

    #[test]
    fn test_checksum_validation() {
        let mut header = Header::new();
        header.header_checksum[0] = 0xFF; // Corrupt
        let bytes = header.to_bytes();
        let result = Header::from_bytes(&bytes);
        assert!(result.is_err());
    }

    #[test]
    fn test_version_checking() {
        let header = Header::new();
        assert!(header.is_compatible(&Version::new(1, 0, 0)));
    }
}
```

**Coverage Target**: >95%

---

#### WAL (`src/io/wal.rs`)

**Test Cases:**
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_wal_append() {
        let mut wal = Wal::create(tempfile::tempdir().unwrap()).await.unwrap();
        let entry = WalEntry:: Observation(obs);
        let seq = wal.append(entry).await.unwrap();
        assert_eq!(seq, 0);
    }

    #[tokio::test]
    async fn test_wal_checkpoint() {
        let mut wal = Wal::create(...).await.unwrap();
        // Add entries
        wal.checkpoint().await.unwrap();
        assert!(wal.is_empty());
    }

    #[tokio::test]
    async fn test_wal_overflow() {
        let mut wal = Wal::with_capacity(1024).await.unwrap();
        // Fill beyond capacity
        for i in 0..2000 {
            wal.append(make_entry(i)).await.unwrap();
        }
        // Should auto-checkpoint at 75%
    }

    #[tokio::test]
    async fn test_wal_replay() {
        let mut wal = Wal::create(...).await.unwrap();
        let entry = WalEntry::Observation(obs);
        wal.append(entry.clone()).await.unwrap();
        wal.flush().await.unwrap();

        let wal2 = Wal::open(...).await.unwrap();
        let entries = wal2.replay().await.unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0], entry);
    }

    #[tokio::test]
    async fn test_wal_crash_recovery() {
        let mut wal = Wal::create(...).await.unwrap();
        // Add entries
        wal.append(...).await.unwrap();
        // Simulate crash (don't flush)
        drop(wal);

        // Recover
        let wal2 = Wal::open(...).await.unwrap();
        let entries = wal2.replay().await.unwrap();
        // Should recover unflushed entries
    }
}
```

**Coverage Target**: >90%

---

#### Frame Compression (`src/frame.rs`)

**Test Cases:**
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_frame_creation() {
        let frame = Frame::new(FrameType::Observation, data.clone());
        assert_eq!(frame.frame_type, FrameType::Observation);
    }

    #[test]
    fn test_zstd_compression() {
        let frame = Frame::new(FrameType::Observation, large_data);
        assert!(frame.compressed_size < frame.uncompressed_size);
    }

    #[test]
    fn test_checksum_validation() {
        let frame = Frame::new(...);
        let checksum1 = frame.checksum;
        let bytes = frame.to_bytes();
        let frame2 = Frame::from_bytes(&bytes).unwrap();
        assert_eq!(frame2.checksum, checksum1);
    }

    #[test]
    fn test_corruption_detection() {
        let mut frame = Frame::new(...);
        let mut bytes = frame.to_bytes();
        bytes[100] = 0xFF; // Corrupt
        let result = Frame::from_bytes(&bytes);
        assert!(result.is_err()); // Checksum mismatch
    }

    #[test]
    fn test_blob_reader() {
        let frame = Frame::new_with_blob(large_blob);
        let reader = frame.blob_reader().unwrap();
        assert_eq!(reader.len(), large_blob.len());
    }
}
```

**Coverage Target**: >90%

---

#### Tantivy Integration (`src/index/lex.rs`)

**Test Cases:**
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_index_creation() {
        let index = LexIndex::create(tempdir).unwrap();
        assert!(index.exists());
    }

    #[test]
    fn test_add_document() {
        let mut index = LexIndex::create(tempdir).unwrap();
        let obs = make_observation();
        index.add(obs.clone()).unwrap();
        let results = index.search("content", 10).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, obs.id);
    }

    #[test]
    fn test_bm25_scoring() {
        let mut index = LexIndex::create(tempdir).unwrap();
        // Add documents with term frequencies
        // Verify BM25 scores match expected
    }

    #[test]
    fn test_multi_field_search() {
        let mut index = LexIndex::create(tempdir).unwrap();
        let obs = Observation {
            content: "file content",
            tags: vec!["file".to_string()],
            ...
        };
        index.add(obs).unwrap();
        let results = index.search("file", 10).unwrap();
        assert!(results.len() >= 1);
    }

    #[test]
    fn test_delete_document() {
        let mut index = LexIndex::create(tempdir).unwrap();
        index.add(obs).unwrap();
        index.delete(&obs.id).unwrap();
        let results = index.search("content", 10).unwrap();
        assert_eq!(results.len(), 0);
    }
}
```

**Coverage Target**: >85%

---

#### HNSW Integration (`src/index/vec.rs`)

**Test Cases:**
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hnsw_creation() {
        let index = HnswIndex::new(HnswConfig::default()).unwrap();
        assert_eq!(index.len(), 0);
    }

    #[test]
    fn test_add_vector() {
        let mut index = HnswIndex::new(...).unwrap();
        let embedding = random_vector(1536);
        index.add("id1", &embedding).unwrap();
        assert_eq!(index.len(), 1);
    }

    #[test]
    fn test_nearest_neighbors() {
        let mut index = HnswIndex::new(...).unwrap();
        let query = random_vector(1536);
        index.add("id1", &similar_vector).unwrap();
        index.add("id2", &dissimilar_vector).unwrap();

        let results = index.search(&query, 5).unwrap();
        assert_eq!(results[0].id, "id1"); // Most similar
    }

    #[test]
    fn test_cosine_similarity() {
        let v1 = vec![1.0, 0.0, 0.0];
        let v2 = vec![1.0, 0.0, 0.0];
        let sim = cosine_similarity(&v1, &v2);
        assert_eq!(sim, 1.0); // Identical
    }

    #[test]
    fn test_parameter_tuning() {
        let config = HnswConfig {
            m: 16,
            ef_construction: 200,
            ...
        };
        let index = HnswIndex::new(config).unwrap();
        // Build and search
        // Measure recall vs build time
    }
}
```

**Coverage Target**: >85%

---

#### Hybrid Search (`src/search/hybrid.rs`)

**Test Cases:**
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rrf_algorithm() {
        let lex_results = vec![
            LexResult { id: "A", rank: 1 },
            LexResult { id: "B", rank: 2 },
        ];
        let vec_results = vec![
            VecResult { id: "B", rank: 1 },
            VecResult { id: "C", rank: 2 },
        ];

        let results = reciprocal_rank_fusion(
            lex_results,
            vec_results,
            60,  // k
            0.5, // alpha
        );

        // B should rank highest (rank 1 in both)
        assert_eq!(results[0].id, "B");
    }

    #[test]
    fn test_alpha_weighting() {
        // alpha = 1.0 (text only)
        let results1 = rrf(..., alpha=1.0);
        assert_eq!(results1[0].source, "lex");

        // alpha = 0.0 (vector only)
        let results2 = rrf(..., alpha=0.0);
        assert_eq!(results2[0].source, "vec");
    }

    #[test]
    fn test_score_normalization() {
        // Scores should be normalized to [0, 1]
        let results = rrf(...);
        for r in &results {
            assert!(r.score >= 0.0 && r.score <= 1.0);
        }
    }

    #[test]
    fn test_top_k_selection() {
        let results = rrf(..., k=10);
        assert!(results.len() <= 10);
    }
}
```

**Coverage Target**: **100%** (Critical Path)

---

### Integration Tests

#### MemvidStore (`src/memvid.rs`)

**Test Cases:**
```rust
#[tokio::test]
async fn test_create_open_close() {
    let path = tempfile::NamedTempFile::new().unwrap();
    let mut store = ClaudeMemStore::create(path.path()).await.unwrap();
    store.close().await.unwrap();

    let store2 = ClaudeMemStore::open(path.path()).await.unwrap();
    assert!(store2.is healthy());
}

#[tokio::test]
async fn test_crud_operations() {
    let mut store = ClaudeMemStore::create(...).await.unwrap();

    // Create
    let obs = make_observation();
    store.create_observation(obs.clone()).await.unwrap();

    // Read
    let retrieved = store.get_observation(&obs.id).await.unwrap();
    assert_eq!(retrieved.unwrap(), obs);

    // Update
    let obs2 = Observation { ... };
    store.update_observation(obs2.clone()).await.unwrap();

    // Delete
    store.delete_observation(&obs2.id).await.unwrap();
    let result = store.get_observation(&obs2.id).await.unwrap();
    assert!(result.is_none());
}

#[tokio::test]
async fn test_search() {
    let mut store = ClaudeMemStore::create(...).await.unwrap();
    // Add 1000 observations
    for i in 0..1000 {
        store.create_observation(make_obs(i)).await.unwrap();
    }

    let results = store.search("test query", 10).await.unwrap();
    assert_eq!(results.len(), 10);
}

#[tokio::test]
async fn test_timeline() {
    let mut store = ClaudeMemStore::create(...).await.unwrap();
    let session_id = "sess-123";

    // Add observations with different timestamps
    for i in 0..10 {
        let mut obs = make_observation();
        obs.session_id = session_id.clone();
        obs.timestamp = Utc::now() + Duration::seconds(i);
        store.create_observation(obs).await.unwrap();
    }

    let timeline = store.timeline(session_id, start, end).await.unwrap();
    assert_eq!(timeline.len(), 10);
    // Verify chronological order
}

#[tokio::test]
async fn test_crash_recovery() {
    let mut store = ClaudeMemStore::create(...).await.unwrap();
    // Add observations
    for i in 0..100 {
        store.create_observation(make_obs(i)).await.unwrap();
    }

    // Simulate crash (don't flush)
    drop(store);

    // Recover
    let store2 = ClaudeMemStore::open(...).await.unwrap();
    // Verify all data recovered
    let results = store2.search("*", 1000).await.unwrap();
    assert_eq!(results.len(), 100);
}
```

**Coverage Target**: >80%

---

### Performance Benchmarks

**Using Criterion:**

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn benchmark_write(c: &mut Criterion) {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let mut store = rt.block_on(ClaudeMemStore::create(...)).unwrap();

    c.bench_function("write_observation", |b| {
        b.iter(|| {
            let obs = make_observation();
            rt.block_on(store.create_observation(black_box(obs))).unwrap();
        });
    });
}

fn benchmark_search(c: &mut Criterion) {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let mut store = rt.block_on(ClaudeMemStore::create(...)).unwrap();
    // Populate with 10K observations
    rt.block_on(populate(&mut store, 10_000)).unwrap();

    c.bench_function("search_10k", |b| {
        b.iter(|| {
            rt.block_on(store.search(black_box("query"), 10)).unwrap();
        });
    });
}

criterion_group!(benches, benchmark_write, benchmark_search);
criterion_main!(benches);
```

**Performance Targets:**
- Write: >1000 ops/s
- Search: <100ms (p95) for 10K observations

---

## Phase 3: Hat System Testing

### Unit Tests

#### HatRegistry

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_register_hat() {
        let mut registry = HatRegistry::new();
        let hat = make_hat("capture");
        registry.register(hat).unwrap();
        assert_eq!(registry.len(), 1);
    }

    #[test]
    fn test_topic_matching() {
        let mut registry = HatRegistry::new();
        let hat = Hat {
            subscriptions: vec![Topic::new("observation.captured")],
            ...
        };
        registry.register(hat).unwrap();

        let event = Event {
            type: "observation.captured",
            ...
        };
        let subs = registry.subscribers(&event);
        assert_eq!(subs.len(), 1);
    }

    #[test]
    fn test_wildcard_matching() {
        let hat = Hat {
            subscriptions: vec![Topic::new("*.error")],
            ...
        };
        registry.register(hat).unwrap();

        let event = Event { type: "storage.error", ... };
        let subs = registry.subscribers(&event);
        assert_eq!(subs.len(), 1); // Matches "*.error"
    }
}
```

**Coverage Target**: >85%

---

#### EventBus

```rust
#[tokio::test]
async fn test_publish_subscribe() {
    let mut bus = EventBus::new();
    let rx = bus.subscribe(Topic::new("test.event")).await;

    let event = Event { type: "test.event", data: ... };
    bus.publish(event).await.unwrap();

    let received = rx.recv().await.unwrap();
    assert_eq!(received.type, "test.event");
}

#[tokio::test]
async fn test_event_chaining() {
    let mut bus = EventBus::new();

    // Hat A publishes "a.done"
    // Hat B subscribes to "a.done" and publishes "b.done"
    // Hat C subscribes to "b.done"

    // Verify chain: A -> B -> C
}

#[tokio::test]
async fn test_error_handling() {
    let mut bus = EventBus::new();

    // Register hat that fails
    bus.register(failing_hat).await;

    let event = Event { type: "test", ... };
    let results = bus.publish(event).await.unwrap();

    // Should return error for failing hat
    assert!(results.iter().any(|r| r.is_err()));
}
```

**Coverage Target**: >80%

---

### Integration Tests

#### End-to-End Event Flow

```rust
#[tokio::test]
async fn test_observation_capture_to_storage() {
    // Setup: Start EventBus, register hats
    let mut bus = EventBus::new();
    bus.register(ObservationCaptureHat::new()).await;
    bus.register(StorageHat::new(store)).await;

    // Trigger: Publish tool.use event
    let event = Event {
        type: "tool.use",
        data: json!({"tool": "read_file", "path": "/test"}),
    };
    bus.publish(event).await.unwrap();

    // Verify: Observation stored
    let results = store.search("read_file", 10).await.unwrap();
    assert!(results.len() >= 1);
}

#[tokio::test]
async fn test_compression_flow() {
    // Capture → Compression → Storage
    // Verify summary created
}

#[tokio::test]
async fn test_retrieval_flow() {
    // Search request → RetrievalHat → InjectionHat
    // Verify results formatted correctly
}
```

**Coverage Target**: >75%

---

## Phase 4: FFI Bridge Testing

### Unit Tests

#### Type Mapping

```rust
#[test]
fn test_observation_serialization() {
    let obs = Observation {
        id: "obs-123".to_string(),
        timestamp: Utc::now(),
        ...
    };

    let json = serde_json::to_string(&obs).unwrap();
    let obs2: Observation = serde_json::from_str(&json).unwrap();
    assert_eq!(obs.id, obs2.id);
}
```

---

### Integration Tests

#### Node.js Integration

**JavaScript Test File:**
```javascript
const assert = require('assert');
const { ClaudeMem } = require('./claudemem-ffi');

describe('FFI Bridge', () => {
    let mem;

    before(async () => {
        mem = new ClaudeMem();
        await mem.startDaemon('./test.cmem');
    });

    after(async () => {
        await mem.stopDaemon();
    });

    it('should capture observation', async () => {
        const id = await mem.captureObservation({
            sessionId: 'sess-123',
            type: 'tool_use',
            content: 'Read file',
            metadata: { path: '/test' }
        });
        assert.ok(id.startsWith('obs-'));
    });

    it('should search memories', async () => {
        const results = await mem.searchMemories('file', 10);
        assert(results.length >= 1);
    });

    it('should handle errors', async () => {
        try {
            await mem.captureObservation({ invalid: 'data' });
            assert.fail('Should throw');
        } catch (err) {
            assert.ok(err.message);
        }
    });
});
```

**Run with:** `npm test` (or `bun test`)

---

### Memory Leak Tests

```rust
#[test]
fn test_no_memory_leak() {
    // Use valgrind or heaptrack
    // Run for 1M iterations
    for i in 0..1_000_000 {
        let obs = make_observation();
        let json = serde_json::to_string(&obs).unwrap();
        let _obs2: Observation = serde_json::from_str(&json).unwrap();
    }
    // Check memory usage is stable
}
```

**Long-Running Test:**
```javascript
// Run for 24 hours
setInterval(async () => {
    await mem.captureObservation(...);
    const results = await mem.searchMemories('test', 10);
    // Monitor memory usage
}, 1000);
```

---

## Phase 7: Comprehensive Testing

### Compatibility Tests

#### Side-by-Side Comparison

```rust
#[tokio::test]
async fn test_search_accuracy_vs_typescript() {
    // Use same test data for both Rust and TypeScript
    let test_data = load_test_data();

    // Rust version
    let rust_store = ClaudeMemStore::create(...).await.unwrap();
    for obs in &test_data {
        rust_store.create_observation(obs.clone()).await.unwrap();
    }
    let rust_results = rust_store.search("query", 10).await.unwrap();

    // TypeScript version (via FFI or HTTP)
    let ts_results = call_typescript_search("query", 10).await;

    // Compare top-10 overlap
    let overlap = calculate_overlap(&rust_results, &ts_results);
    assert!(overlap >= 0.9); // 90% overlap target
}
```

---

### Real Workflow Tests

**Test with actual Claude Code:**
1. Create new Claude Code session
2. Use claude-mem hook scripts
3. Capture observations
4. Trigger compression
5. Search for memories
6. Verify context injection

**Manual Testing Checklist:**
- [ ] Hook scripts install correctly
- [ ] Observations are captured
- [ ] Summaries are created
- [ ] Search returns relevant results
- [ ] Context is injected correctly
- [ ] No crashes or errors

---

## Tools and Infrastructure

### Testing Tools

| Tool | Purpose | Usage |
|------|---------|-------|
| `cargo test` | Unit tests | `cargo test --workspace` |
| `cargo bench` | Benchmarks | `cargo bench --workspace` |
| `tarpaulin` | Coverage | `cargo tarpaulin --workspace` |
| `loom` | Concurrency | `cargo test --features loom` |
| `criterion` | Benchmarking | Included in benches |
| `valgrind` | Memory leaks | `valgrind ./target/release/binary` |
| `heaptrack` | Memory profiling | `heaptrack ./binary` |

### CI/CD Pipeline

**GitHub Actions:**
```yaml
name: Test

on: [push, pull_request]

jobs:
  test:
    runs-on: ${{ matrix.os }}
    strategy:
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
        rust: [stable, nightly]

    steps:
      - uses: actions/checkout@v3
      - uses: actions-rust-lang/setup-rust-toolchain@v1

      - name: Run tests
        run: cargo test --workspace --all-features

      - name: Run benchmarks
        run: cargo bench --workspace

      - name: Check coverage
        run: |
          cargo install cargo-tarpaulin
          cargo tarpaulin --workspace --out Xml

      - name: Upload coverage
        uses: codecov/codecov-action@v3
```

---

## Test Documentation

### Test Organization

```
claudemem-rust/
├── claudemem-core/
│   ├── src/
│   │   └── *.rs
│   └── tests/
│       └── integration_tests.rs
├── claudemem-store/
│   ├── benches/
│   │   ├── write_bench.rs
│   │   └── search_bench.rs
│   └── tests/
│       └── crash_recovery_tests.rs
└── claudemem-ffi/
    └── tests/
        └── nodejs_integration.js
```

### Naming Conventions

- Unit tests: `mod tests` at bottom of file
- Integration tests: `tests/` directory
- Benchmarks: `benches/` directory
- Test functions: `test_<functionality>`
- Benchmark functions: `bench_<functionality>`

---

## Summary

### Coverage Goals

| Phase | Target | Critical Path |
|-------|--------|--------------|
| Phase 2 (Storage) | >85% | 100% |
| Phase 3 (Hats) | >80% | N/A |
| Phase 4 (FFI) | >80% | 100% |
| Phase 5 (API) | >75% | N/A |
| Phase 6 (Migration) | >85% | 100% |
| **Overall** | **>80%** | **100%** |

### Testing Timeline

| Week | Activity |
|------|----------|
| Each phase | Write unit tests alongside code |
| Phase 2 end | Storage integration tests, benchmarks |
| Phase 3 end | Hat integration tests |
| Phase 4 end | FFI integration tests, memory leak tests |
| Phase 6 end | Migration validation tests |
| Phase 7 end | Full end-to-end tests, compatibility tests |

### Success Criteria

- All tests pass continuously
- Coverage >80% across all crates
- Performance benchmarks meet targets
- Compatibility verified with TypeScript version
- No memory leaks detected
- Real user workflows tested successfully

---

**Document Version**: 1.0
**Last Updated**: 2026-02-05
**Owner**: Migration Planner Hat
**Next Review**: Start of Phase 2
