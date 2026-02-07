// Performance benchmarks for claudemem

use claudemem_core::Memory;
use claudemem_store::MemStore;
use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use tempfile::TempDir;

fn bench_store_memory(c: &mut Criterion) {
    let mut group = c.benchmark_group("store_memory");

    for size in [10, 100, 1000].iter() {
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &size| {
            let temp_dir = TempDir::new().unwrap();
            let db_path = temp_dir.path().join("bench.cmem");

            let mut store = MemStore::create(&db_path).unwrap();

            b.iter(|| {
                let memory = Memory::new(
                    claudemem_core::MemoryType::Pattern,
                    "x".repeat(size),
                    vec![],
                );

                store.store_memory(black_box(&memory)).unwrap();
            });
        });
    }

    group.finish();
}

fn bench_search(c: &mut Criterion) {
    let mut group = c.benchmark_group("search");

    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("bench.cmem");

    let mut store = MemStore::create(&db_path).unwrap();

    // Pre-populate with data
    for i in 0..1000 {
        let memory = Memory::new(
            claudemem_core::MemoryType::Pattern,
            format!("Test content {}", i),
            vec![],
        );
        store.store_memory(&memory).unwrap();
    }

    group.bench_function("search_1000_items", |b| {
        b.iter(|| {
            store.search(black_box("test"), 100).unwrap();
        });
    });

    group.finish();
}

fn bench_startup_time(c: &mut Criterion) {
    c.bench_function("startup_time", |b| {
        let temp_dir = TempDir::new().unwrap();
        let db_path = temp_dir.path().join("bench.cmem");

        MemStore::create(&db_path).unwrap();

        b.iter(|| {
            MemStore::open(black_box(&db_path)).unwrap();
        });
    });
}

criterion_group!(
    benches,
    bench_store_memory,
    bench_search,
    bench_startup_time
);
criterion_main!(benches);
