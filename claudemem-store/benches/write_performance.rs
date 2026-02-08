// Performance benchmarks for claudemem-store
// Uses Criterion.rs for accurate measurements and comparisons

use claudemem_core::{Memory, MemoryType, Observation, ObservationType};
use claudemem_store::MemStore;
use criterion::{criterion_group, criterion_main, Criterion};

fn test_memory() -> Memory {
    Memory::new(
        MemoryType::Pattern,
        "Test memory content".to_string(),
        vec!["test".to_string(), "benchmark".to_string()],
    )
}

fn test_observation(session_id: &str, seq: u64) -> Observation {
    Observation {
        id: format!("obs-{}-{}", session_id, seq),
        timestamp: chrono::Utc::now(),
        session_id: session_id.to_string(),
        observation_type: ObservationType::UserMessage,
        content: format!("Test observation #{}", seq),
        metadata: std::collections::HashMap::new(),
        embeddings: None,
        tags: vec![],
    }
}

fn benchmark_temp_db() -> (tempfile::TempDir, String) {
    let dir = tempfile::tempdir().expect("Failed to create temp dir");
    let db_path = dir.path().join("test.cmem").to_string_lossy().to_string();
    (dir, db_path)
}

/// Benchmark single memory write operation
fn bench_write_single(c: &mut Criterion) {
    c.bench_function("write_single_memory", |b| {
        b.iter(|| {
            let (_dir, db_path) = benchmark_temp_db();
            let mut store = MemStore::create(&db_path).unwrap();
            let memory = test_memory();
            store.store_memory(&memory).unwrap()
        })
    });
}

/// Benchmark batch memory writes (100 memories)
fn bench_write_batch_100(c: &mut Criterion) {
    c.bench_function("write_batch_100_memories", |b| {
        b.iter(|| {
            let (_dir, db_path) = benchmark_temp_db();
            let mut store = MemStore::create(&db_path).unwrap();
            for _ in 0..100 {
                let memory = test_memory();
                store.store_memory(&memory).unwrap();
            }
        })
    });
}

/// Benchmark batch observation writes (100 observations)
fn bench_write_obs_batch_100(c: &mut Criterion) {
    c.bench_function("write_batch_100_observations", |b| {
        b.iter(|| {
            let (_dir, db_path) = benchmark_temp_db();
            let mut store = MemStore::create(&db_path).unwrap();
            for i in 0..100 {
                let obs = test_observation("test-session", i);
                store.store_observation(obs).unwrap();
            }
        })
    });
}

/// Benchmark batch memory writes (1000 memories)
fn bench_write_batch_1000(c: &mut Criterion) {
    c.bench_function("write_batch_1000_memories", |b| {
        b.iter(|| {
            let (_dir, db_path) = benchmark_temp_db();
            let mut store = MemStore::create(&db_path).unwrap();
            for _ in 0..1000 {
                let memory = test_memory();
                store.store_memory(&memory).unwrap();
            }
        })
    });
}

/// Benchmark batch observation writes (1000 observations)
fn bench_write_obs_batch_1000(c: &mut Criterion) {
    c.bench_function("write_batch_1000_observations", |b| {
        b.iter(|| {
            let (_dir, db_path) = benchmark_temp_db();
            let mut store = MemStore::create(&db_path).unwrap();
            for i in 0..1000 {
                let obs = test_observation("test-session", i);
                store.store_observation(obs).unwrap();
            }
        })
    });
}

/// Benchmark store creation time
fn bench_store_creation(c: &mut Criterion) {
    c.bench_function("store_creation", |b| {
        b.iter(|| {
            let (_dir, db_path) = benchmark_temp_db();
            MemStore::create(&db_path).unwrap()
        })
    });
}

/// Benchmark store open time
fn bench_store_open(c: &mut Criterion) {
    // Setup: Create a store with data
    let (_dir, db_path) = benchmark_temp_db();
    {
        let mut store = MemStore::create(&db_path).unwrap();
        for i in 0..100 {
            let obs = test_observation("test-session", i);
            store.store_observation(obs).unwrap();
        }
    }

    c.bench_function("store_open", |b| {
        b.iter(|| {
            let store = MemStore::open(&db_path).unwrap();
            store
        })
    });
}

criterion_group!(
    benches,
    bench_write_single,
    bench_write_batch_100,
    bench_write_obs_batch_100,
    bench_write_batch_1000,
    bench_write_obs_batch_1000,
    bench_store_creation,
    bench_store_open
);

criterion_main!(benches);
