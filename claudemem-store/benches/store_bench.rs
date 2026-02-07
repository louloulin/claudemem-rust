use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use claudemem_store::MemStore;
use claudemem_core::{Observation, ObservationType};
use std::collections::HashMap;
use tempfile::TempDir;
use chrono::Utc;

fn create_test_observation(session_id: &str, seq: u64) -> Observation {
    let mut metadata = HashMap::new();
    metadata.insert("test".to_string(), "true".to_string());
    metadata.insert("seq".to_string(), seq.to_string());

    Observation {
        id: format!("obs-{}-{}", session_id, seq),
        timestamp: Utc::now(),
        session_id: session_id.to_string(),
        observation_type: ObservationType::UserMessage,
        content: format!("Test observation #{}", seq),
        metadata,
        embeddings: None,
        tags: vec![],
    }
}

fn bench_write(c: &mut Criterion) {
    let mut group = c.benchmark_group("write");
    group.sample_size(10);
    
    for size in [100, 1000].iter() {
        group.throughput(Throughput::Elements(*size as u64));
        
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &size| {
            let temp_dir = TempDir::new().unwrap();
            let store_path = temp_dir.path().join("test.cmem");
            let mut store = MemStore::create(&store_path).unwrap();
            
            b.iter(|| {
                for i in 0..size {
                    let obs = create_test_observation("test-session", i);
                    black_box(store.store_observation(obs).unwrap());
                }
            });
        });
    }
    
    group.finish();
}

criterion_group!(benches, bench_write);
criterion_main!(benches);
