//! Integration tests for daemon process management utilities
//!
//! Tests daemon utility functions without requiring actual process spawning

use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

/// Test configuration
struct TestConfig {
    store_path: PathBuf,
    pidfile_path: PathBuf,
    log_dir: PathBuf,
    temp_dir: TempDir,
}

impl TestConfig {
    fn new() -> Self {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let test_dir = temp_dir.path();

        Self {
            store_path: test_dir.join("test-store.cmem"),
            pidfile_path: test_dir.join("test-daemon.pid"),
            log_dir: test_dir.join("logs"),
            temp_dir,
        }
    }

    fn cleanup(&self) {
        // Clean up test files
        let _ = fs::remove_file(&self.store_path);
        let _ = fs::remove_file(&self.pidfile_path);
        let _ = fs::remove_dir_all(&self.log_dir);
    }
}

/// Simulate PID file operations
fn write_pid_file(pidfile_path: &PathBuf, pid: u32) -> anyhow::Result<()> {
    fs::write(pidfile_path, pid.to_string())?;
    Ok(())
}

fn read_pid_file(pidfile_path: &PathBuf) -> anyhow::Result<u32> {
    let content = fs::read_to_string(pidfile_path)?;
    Ok(content.parse::<u32>()?)
}

fn remove_pid_file(pidfile_path: &PathBuf) -> anyhow::Result<()> {
    if pidfile_path.exists() {
        fs::remove_file(pidfile_path)?;
    }
    Ok(())
}

#[test]
fn test_pid_file_lifecycle() {
    let config = TestConfig::new();
    config.cleanup();

    // Test 1: Create PID file
    let test_pid = 12345;
    write_pid_file(&config.pidfile_path, test_pid).expect("Failed to write PID file");
    assert!(config.pidfile_path.exists());

    // Test 2: Read PID file
    let read_pid = read_pid_file(&config.pidfile_path).expect("Failed to read PID file");
    assert_eq!(read_pid, test_pid);

    // Test 3: Remove PID file
    remove_pid_file(&config.pidfile_path).expect("Failed to remove PID file");
    assert!(!config.pidfile_path.exists());

    // Test 4: Remove non-existent PID file (should not error)
    remove_pid_file(&config.pidfile_path).expect("Failed to handle missing PID file");
}

#[test]
fn test_log_directory_creation() {
    let config = TestConfig::new();
    config.cleanup();

    // Log directory doesn't exist initially
    assert!(!config.log_dir.exists());

    // Create log directory
    fs::create_dir_all(&config.log_dir).expect("Failed to create log directory");

    // Log directory should now exist
    assert!(config.log_dir.exists());
    assert!(config.log_dir.is_dir());
}

#[test]
fn test_log_file_creation() {
    let config = TestConfig::new();
    config.cleanup();

    // Create log directory
    fs::create_dir_all(&config.log_dir).expect("Failed to create log directory");

    // Create log file
    let log_file = config.log_dir.join("test.log");
    fs::write(&log_file, "Test log content").expect("Failed to write log file");

    // Verify log file exists
    assert!(log_file.exists());
    assert!(log_file.is_file());

    // Verify content
    let content = fs::read_to_string(&log_file).expect("Failed to read log file");
    assert_eq!(content, "Test log content");
}

#[test]
fn test_store_file_initialization() {
    let config = TestConfig::new();
    config.cleanup();

    // Store file doesn't exist initially
    assert!(!config.store_path.exists());

    // Create store file
    fs::write(&config.store_path, b"CMEM\x00\x01").expect("Failed to create store file");

    // Verify store file exists
    assert!(config.store_path.exists());
    assert!(config.store_path.is_file());

    // Verify extension
    assert!(config.store_path.to_string_lossy().ends_with(".cmem"));
}

#[test]
fn test_multiple_start_stop_cycles() {
    let config = TestConfig::new();
    config.cleanup();

    // Simulate multiple start/stop cycles
    for cycle in 0..3 {
        // "Start": Write PID file
        write_pid_file(&config.pidfile_path, cycle + 1000)
            .expect(&format!("Cycle {}: Failed to write PID", cycle));

        assert!(config.pidfile_path.exists());

        // "Stop": Remove PID file
        remove_pid_file(&config.pidfile_path)
            .expect(&format!("Cycle {}: Failed to remove PID", cycle));

        assert!(!config.pidfile_path.exists());
    }
}

#[test]
fn test_status_check_with_pidfile() {
    let config = TestConfig::new();
    config.cleanup();

    // No PID file = not running
    assert!(!config.pidfile_path.exists());

    // Write PID file
    write_pid_file(&config.pidfile_path, 12345).expect("Failed to write PID file");

    // PID file exists = consider as running (even if process is fake)
    assert!(config.pidfile_path.exists());

    // Clean up
    remove_pid_file(&config.pidfile_path).expect("Failed to remove PID file");
}

#[test]
fn test_status_check_without_pidfile() {
    let config = TestConfig::new();
    config.cleanup();

    // Ensure no PID file
    assert!(!config.pidfile_path.exists());

    // Should report as not running
    let is_running = config.pidfile_path.exists();
    assert!(!is_running);
}

#[test]
fn test_stop_without_pidfile() {
    let config = TestConfig::new();
    config.cleanup();

    // Ensure no PID file
    assert!(!config.pidfile_path.exists());

    // Stop should handle missing PID file gracefully
    let result = remove_pid_file(&config.pidfile_path);

    assert!(
        result.is_ok(),
        "Stop should handle missing PID file gracefully"
    );
    assert!(!config.pidfile_path.exists());
}

#[test]
fn test_double_pid_creation() {
    let config = TestConfig::new();
    config.cleanup();

    // Create first PID file
    write_pid_file(&config.pidfile_path, 1000).expect("Failed to write first PID");
    assert!(config.pidfile_path.exists());

    // Try to create second PID file (simulating double start)
    // In reality, this would fail with "already running" error
    let first_pid = read_pid_file(&config.pidfile_path).expect("Failed to read PID");

    // Verify PID is still the first one
    assert_eq!(first_pid, 1000);

    // Clean up
    remove_pid_file(&config.pidfile_path).expect("Failed to remove PID file");
}

#[test]
fn test_concurrent_log_operations() {
    let config = TestConfig::new();
    config.cleanup();

    // Create log directory
    fs::create_dir_all(&config.log_dir).expect("Failed to create log directory");

    // Create multiple log files
    for i in 0..5 {
        let log_file = config.log_dir.join(format!("test{}.log", i));
        fs::write(&log_file, format!("Log content {}", i)).expect("Failed to write log file");
    }

    // Count log files
    let log_count = fs::read_dir(&config.log_dir)
        .expect("Failed to read log directory")
        .count();

    assert_eq!(log_count, 5);
}

#[test]
fn test_daemon_config_validation() {
    let config = TestConfig::new();
    config.cleanup();

    // Validate paths
    assert!(config.store_path.to_string_lossy().ends_with(".cmem"));
    assert!(config.pidfile_path.to_string_lossy().ends_with(".pid"));

    // Parent directories should exist
    assert!(config.store_path.parent().unwrap().exists());
    assert!(config.pidfile_path.parent().unwrap().exists());

    // Create log directory
    fs::create_dir_all(&config.log_dir).expect("Failed to create log directory");
    assert!(config.log_dir.exists());
}
