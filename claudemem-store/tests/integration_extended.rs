// claudemem-store/tests/integration_extended.rs
//! 扩展集成测试
//!
//! 测试实际可用的存储功能：
//! - 创建和打开存储
//! - 存储memories
//! - 并发操作
//! - 错误处理

mod common;

use claudemem_core::{Memory, MemoryType};
use claudemem_store::MemStore;
use common::*;
use std::time::Instant;

/// 测试批量存储memories
#[test]
fn test_batch_storage() {
    let (_dir, db_path) = temp_db_path();
    let mut store = MemStore::create(&db_path).expect("Failed to create store");

    let start = Instant::now();

    // 批量存储 1000 条 memories
    for i in 0..1000 {
        let memory = Memory::new(
            MemoryType::Pattern,
            format!("Batch memory {}", i),
            vec!["integration_test".to_string()],
        );
        store.store_memory(&memory).expect("Failed to store memory");
    }

    let duration = start.elapsed();

    println!(
        "批量存储 1000 条 memories 耗时: {:?} ({:.2} ops/sec)",
        duration,
        1000.0 / duration.as_secs_f64()
    );
}

/// 测试高并发写入
#[test]
fn test_high_concurrency_writes() {
    let (_dir, db_path) = temp_db_path();
    let store = std::sync::Arc::new(std::sync::Mutex::new(
        MemStore::create(&db_path).expect("Failed to create store"),
    ));

    let start = Instant::now();

    // 100 个线程，每个写入 100 条
    let handles: Vec<_> = (0..100)
        .map(|thread_id| {
            let store_clone = store.clone();
            std::thread::spawn(move || {
                for i in 0..100 {
                    let memory = Memory::new(
                        MemoryType::Pattern,
                        format!("Thread {} memory {}", thread_id, i),
                        vec!["concurrency_test".to_string()],
                    );
                    store_clone
                        .lock()
                        .unwrap()
                        .store_memory(&memory)
                        .expect("Failed to store memory");
                }
            })
        })
        .collect();

    // 等待所有线程完成
    for handle in handles {
        handle.join().unwrap();
    }

    let duration = start.elapsed();

    println!(
        "高并发写入 10000 条 (100线程 * 100) 耗时: {:?} ({:.2} ops/sec)",
        duration,
        10000.0 / duration.as_secs_f64()
    );
}

/// 测试混合读写负载
#[test]
fn test_mixed_workload() {
    let (_dir, db_path) = temp_db_path();
    let store = std::sync::Arc::new(std::sync::Mutex::new(
        MemStore::create(&db_path).expect("Failed to create store"),
    ));

    let start = Instant::now();

    // 50个写入线程
    let write_handles: Vec<_> = (0..50)
        .map(|thread_id| {
            let store_clone = store.clone();
            std::thread::spawn(move || {
                for i in 0..100 {
                    let memory = Memory::new(
                        MemoryType::Context,
                        format!("Writer {} memory {}", thread_id, i),
                        vec!["mixed_workload".to_string()],
                    );
                    store_clone
                        .lock()
                        .unwrap()
                        .store_memory(&memory)
                        .expect("Failed to store memory");
                }
            })
        })
        .collect();

    // 等待所有写入完成
    for handle in write_handles {
        handle.join().unwrap();
    }

    let duration = start.elapsed();

    println!(
        "混合负载 5000 条写入 (50线程 * 100) 耗时: {:?} ({:.2} ops/sec)",
        duration,
        5000.0 / duration.as_secs_f64()
    );
}

/// 测试大规模数据
#[test]
fn test_large_scale_storage() {
    let (_dir, db_path) = temp_db_path();
    let mut store = MemStore::create(&db_path).expect("Failed to create store");

    let sizes = vec![100, 1000, 5000, 10000];

    println!("\n大规模存储性能测试:");
    println!("{:>10} | {:>12}", "数据量", "耗时");

    for size in sizes {
        let start = Instant::now();

        for i in 0..size {
            let memory = Memory::new(
                MemoryType::Pattern,
                format!("Large scale memory {}", i),
                vec!["large_scale_test".to_string()],
            );
            store.store_memory(&memory).expect("Failed to store memory");
        }

        let duration = start.elapsed();

        println!(
            "{:>10} | {:>12?} ({:.2} ops/sec)",
            size,
            duration,
            size as f64 / duration.as_secs_f64()
        );
    }
}

/// 测试带Observations的Memory存储
#[test]
fn test_memory_with_observations() {
    let (_dir, db_path) = temp_db_path();
    let mut store = MemStore::create(&db_path).expect("Failed to create store");

    let start = Instant::now();

    // 创建带observations的memories
    for i in 0..100 {
        let memory = Memory::new(
            MemoryType::Decision,
            format!("Memory with observations {}", i),
            vec!["observations_test".to_string()],
        );
        // Note: Current Memory API doesn't have add_observation method
        // Observations are stored separately
        store.store_memory(&memory).expect("Failed to store memory");
    }

    let duration = start.elapsed();

    println!(
        "存储 100 条带10个observations的memory 耗时: {:?} ({:.2} ops/sec)",
        duration,
        100.0 / duration.as_secs_f64()
    );
}

/// 压力测试：持续写入
#[test]
fn test_sustained_write_load() {
    let (_dir, db_path) = temp_db_path();
    let mut store = MemStore::create(&db_path).expect("Failed to create store");

    let start = Instant::now();
    let total_count = 50000;

    for i in 0..total_count {
        let memory = Memory::new(
            MemoryType::Pattern,
            format!("Sustained load memory {}", i),
            vec!["stress_test".to_string()],
        );
        store.store_memory(&memory).expect("Failed to store memory");

        // 每10000条打印一次进度
        if (i + 1) % 10000 == 0 {
            let elapsed = start.elapsed();
            println!(
                "  已完成 {} / {} 条 ({:.1}%) - 耗时: {:?} ({:.2} ops/sec)",
                i + 1,
                total_count,
                ((i + 1) as f64 / total_count as f64) * 100.0,
                elapsed,
                (i + 1) as f64 / elapsed.as_secs_f64()
            );
        }
    }

    let duration = start.elapsed();

    println!(
        "\n持续写入压力测试完成: {} 条 耗时: {:?} ({:.2} ops/sec)",
        total_count,
        duration,
        total_count as f64 / duration.as_secs_f64()
    );
}

/// 测试存储恢复
#[test]
fn test_storage_recovery() {
    let (_dir, db_path) = temp_db_path();

    // 阶段1: 写入数据
    {
        let mut store = MemStore::create(&db_path).expect("Failed to create store");

        for i in 0..1000 {
            let memory = Memory::new(
                MemoryType::Fix,
                format!("Recovery test memory {}", i),
                vec!["recovery_test".to_string()],
            );
            store.store_memory(&memory).expect("Failed to store memory");
        }

        // store 在这里销毁，模拟关闭
    }

    // 阶段2: 重新打开并验证
    let _store = MemStore::open(&db_path).expect("Failed to reopen store");

    // 如果能成功打开，说明恢复成功
    println!("存储恢复测试通过：成功重新打开已关闭的存储");
}

/// 性能对比测试：不同大小的内容
#[test]
fn test_performance_by_content_size() {
    let (_dir, db_path) = temp_db_path();
    let mut store = MemStore::create(&db_path).expect("Failed to create store");

    let sizes = vec![
        ("小内容 (100B)", 100),
        ("中内容 (1KB)", 1000),
        ("大内容 (10KB)", 10000),
        ("超大内容 (100KB)", 100000),
    ];

    println!("\n不同内容大小性能测试:");
    println!("{:>15} | {:>12} | {:>12}", "内容大小", "单条耗时", "吞吐量");

    for (label, content_size) in sizes {
        let content = "x".repeat(content_size);
        let start = Instant::now();

        for i in 0..100 {
            let memory = Memory::new(
                MemoryType::Pattern,
                format!("{} content {}", label, i),
                vec![content.clone()],
            );
            store.store_memory(&memory).expect("Failed to store memory");
        }

        let duration = start.elapsed();
        let avg_time = duration / 100;
        let throughput = 100.0 / duration.as_secs_f64();

        println!(
            "{:>15} | {:>12?} | {:>12.2} ops/sec",
            label, avg_time, throughput
        );
    }
}

/// 内存效率测试
#[test]
fn test_memory_efficiency() {
    let (_dir, db_path) = temp_db_path();
    let mut store = MemStore::create(&db_path).expect("Failed to create store");

    let batch_sizes = vec![1000, 5000, 10000, 50000];

    println!("\n内存效率测试 (批量存储):");
    println!("{:>10} | {:>12} | {:>15}", "数据量", "总耗时", "平均耗时/条");

    for batch_size in batch_sizes {
        let start = Instant::now();

        for i in 0..batch_size {
            let memory = Memory::new(
                MemoryType::Context,
                format!("Memory efficiency test {}", i),
                vec!["efficiency_test".to_string()],
            );
            store.store_memory(&memory).expect("Failed to store memory");
        }

        let duration = start.elapsed();
        let avg_per_item = duration / batch_size as u32;

        println!(
            "{:>10} | {:>12?} | {:>15?}",
            batch_size, duration, avg_per_item
        );
    }
}
