// Test helper functions

use std::path::PathBuf;
use tempfile::TempDir;

/// Creates a temporary directory for test files
pub fn temp_dir() -> TempDir {
    TempDir::new().expect("Failed to create temp dir")
}

/// Creates a temporary database file path
pub fn temp_db_path() -> (TempDir, PathBuf) {
    let dir = temp_dir();
    let path = dir.path().join("test.cmem");
    (dir, path)
}

/// Asserts that two floats are approximately equal
pub fn assert_approx_eq(a: f64, b: f64, epsilon: f64) {
    let diff = (a - b).abs();
    assert!(
        diff < epsilon,
        "Values not approximately equal: {} vs {} (diff: {})",
        a,
        b,
        diff
    );
}

/// Measures execution time of a function
pub fn measure_time<F, R>(f: F) -> (R, std::time::Duration)
where
    F: FnOnce() -> R,
{
    let start = std::time::Instant::now();
    let result = f();
    let duration = start.elapsed();
    (result, duration)
}

/// Asserts that execution time is within acceptable bounds
pub fn assert_performance(duration: std::time::Duration, max_ms: u64) {
    let max_duration = std::time::Duration::from_millis(max_ms);
    assert!(
        duration < max_duration,
        "Performance threshold exceeded: {:?} > {:?}",
        duration,
        max_duration
    );
}

/// Formats bytes for display
pub fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

/// Gets current memory usage in bytes (platform-specific)
#[cfg(target_os = "linux")]
pub fn memory_usage() -> Option<u64> {
    use std::fs;
    fs::read_to_string("/proc/self/status")
        .ok()?
        .lines()
        .find(|line| line.starts_with("VmRSS:"))
        .and_then(|line| {
            line.split_whitespace()
                .nth(1)
                .and_then(|s| s.parse::<u64>().ok())
        })
        .map(|kb| kb * 1024)
}

/// Gets current memory usage in bytes (platform-specific)
#[cfg(target_os = "macos")]
pub fn memory_usage() -> Option<u64> {
    use std::process::Command;
    let output = Command::new("ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output()
        .ok()?;
    let kb = String::from_utf8(output.stdout)
        .ok()?
        .trim()
        .parse::<u64>()
        .ok()?;
    Some(kb * 1024)
}

/// Gets current memory usage in bytes (platform-specific)
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub fn memory_usage() -> Option<u64> {
    None // Not implemented for this platform
}
