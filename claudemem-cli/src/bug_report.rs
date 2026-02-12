//! Bug Report Diagnostics Module
//!
//! Collects system diagnostics for bug reports.

use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use serde::{Deserialize, Serialize};

/// System diagnostics for bug reports
#[derive(Debug, Serialize, Deserialize)]
pub struct SystemDiagnostics {
    /// Version information
    pub versions: VersionInfo,
    /// Platform information
    pub platform: PlatformInfo,
    /// Path information
    pub paths: PathInfo,
    /// Daemon status
    pub daemon: DaemonStatus,
    /// Store information
    pub store: StoreInfo,
    /// Recent log entries
    pub logs: LogInfo,
    /// Environment variables (sanitized)
    pub environment: HashMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct VersionInfo {
    pub claudemem: String,
    pub rustc: String,
    pub cargo: String,
    pub os: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PlatformInfo {
    pub os: String,
    pub arch: String,
    pub hostname: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PathInfo {
    pub cwd: String,
    pub home: Option<String>,
    pub temp_dir: String,
    pub store_path: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DaemonStatus {
    pub running: bool,
    pub pid: Option<u32>,
    pub port: Option<u16>,
    pub uptime_seconds: Option<u64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StoreInfo {
    pub path: String,
    pub exists: bool,
    pub size_bytes: Option<u64>,
    pub session_count: Option<usize>,
    pub observation_count: Option<usize>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LogInfo {
    pub worker_log: Vec<String>,
    pub error_log: Vec<String>,
}

/// Collect all system diagnostics
pub fn collect_diagnostics(store_path: Option<&str>) -> SystemDiagnostics {
    SystemDiagnostics {
        versions: collect_versions(),
        platform: collect_platform_info(),
        paths: collect_path_info(store_path),
        daemon: check_daemon_status(),
        store: check_store_info(store_path),
        logs: collect_logs(),
        environment: collect_environment(),
    }
}

fn collect_versions() -> VersionInfo {
    VersionInfo {
        claudemem: env!("CARGO_PKG_VERSION").to_string(),
        rustc: run_command("rustc", &["--version"]),
        cargo: run_command("cargo", &["--version"]),
        os: os_info(),
    }
}

fn collect_platform_info() -> PlatformInfo {
    PlatformInfo {
        os: env::consts::OS.to_string(),
        arch: env::consts::ARCH.to_string(),
        hostname: hostname::get()
            .map(|h| h.to_string_lossy().to_string())
            .unwrap_or_else(|_| "unknown".to_string()),
    }
}

fn collect_path_info(store_path: Option<&str>) -> PathInfo {
    PathInfo {
        cwd: env::current_dir()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| "unknown".to_string()),
        home: dirs::home_dir().map(|p| p.to_string_lossy().to_string()),
        temp_dir: env::temp_dir().to_string_lossy().to_string(),
        store_path: store_path.map(|s| s.to_string()),
    }
}

fn check_daemon_status() -> DaemonStatus {
    // Check if daemon is running by looking for PID file
    let pid_file = PathBuf::from("/tmp/claudemem-daemon.pid");

    if let Ok(content) = fs::read_to_string(&pid_file) {
        if let Ok(pid) = content.trim().parse::<u32>() {
            // Check if process is running
            if is_process_running(pid) {
                return DaemonStatus {
                    running: true,
                    pid: Some(pid),
                    port: Some(3000), // Default port
                    uptime_seconds: get_process_uptime(pid),
                };
            }
        }
    }

    DaemonStatus {
        running: false,
        pid: None,
        port: None,
        uptime_seconds: None,
    }
}

fn check_store_info(store_path: Option<&str>) -> StoreInfo {
    let path = store_path.unwrap_or("./claudemem.cmem").to_string();
    let path_buf = PathBuf::from(&path);

    let (exists, size_bytes) = if path_buf.exists() {
        let size = fs::metadata(&path_buf).ok().map(|m| m.len());
        (true, size)
    } else {
        (false, None)
    };

    StoreInfo {
        path,
        exists,
        size_bytes,
        session_count: None, // Would require store access
        observation_count: None,
    }
}

fn collect_logs() -> LogInfo {
    let log_dir = PathBuf::from("/tmp/claudemem-logs");

    let worker_log = read_log_lines(&log_dir.join("worker.log"), 50);
    let error_log = read_log_lines(&log_dir.join("error.log"), 50);

    LogInfo {
        worker_log,
        error_log,
    }
}

fn collect_environment() -> HashMap<String, String> {
    let mut env_map = HashMap::new();

    // Collect relevant environment variables (sanitized)
    let relevant_vars = [
        "RUST_LOG",
        "RUST_BACKTRACE",
        "ANTHROPIC_API_KEY",
        "GEMINI_API_KEY",
        "OPENROUTER_API_KEY",
        "HOME",
        "PATH",
        "SHELL",
    ];

    for var in relevant_vars {
        if let Ok(value) = env::var(var) {
            // Sanitize sensitive values
            if var.contains("API_KEY") || var.contains("KEY") {
                env_map.insert(var.to_string(), "***REDACTED***".to_string());
            } else {
                env_map.insert(var.to_string(), value);
            }
        }
    }

    env_map
}

// Helper functions

fn run_command(cmd: &str, args: &[&str]) -> String {
    Command::new(cmd)
        .args(args)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "not available".to_string())
}

fn os_info() -> String {
    if cfg!(target_os = "macos") {
        run_command("sw_vers", &["-productVersion"])
    } else if cfg!(target_os = "linux") {
        run_command("uname", &["-r"])
    } else if cfg!(target_os = "windows") {
        run_command("ver", &[])
    } else {
        "unknown".to_string()
    }
}

fn is_process_running(pid: u32) -> bool {
    #[cfg(unix)]
    {
        use std::ffi::c_int;
        unsafe {
            libc::kill(pid as i32, 0) == 0
        }
    }
    #[cfg(not(unix))]
    {
        // Fallback: try to read /proc on Linux-like systems
        let proc_path = format!("/proc/{}", pid);
        PathBuf::from(proc_path).exists()
    }
}

fn get_process_uptime(pid: u32) -> Option<u64> {
    // Simple implementation - would need more work for accurate uptime
    None
}

fn read_log_lines(path: &PathBuf, max_lines: usize) -> Vec<String> {
    if let Ok(content) = fs::read_to_string(path) {
        content
            .lines()
            .filter(|l| !l.trim().is_empty())
            .rev()
            .take(max_lines)
            .rev()
            .map(|s| s.to_string())
            .collect()
    } else {
        Vec::new()
    }
}

/// Format diagnostics as markdown
pub fn format_diagnostics(diagnostics: &SystemDiagnostics) -> String {
    let mut output = String::new();

    output.push_str("## System Information\n\n");
    output.push_str("### Versions\n");
    output.push_str(&format!("- ClaudeMem: {}\n", diagnostics.versions.claudemem));
    output.push_str(&format!("- Rust: {}\n", diagnostics.versions.rustc));
    output.push_str(&format!("- Cargo: {}\n", diagnostics.versions.cargo));
    output.push_str(&format!("- OS: {}\n", diagnostics.versions.os));

    output.push_str("\n### Platform\n");
    output.push_str(&format!("- OS: {}\n", diagnostics.platform.os));
    output.push_str(&format!("- Arch: {}\n", diagnostics.platform.arch));
    output.push_str(&format!("- Hostname: {}\n", diagnostics.platform.hostname));

    output.push_str("\n### Paths\n");
    output.push_str(&format!("- Working Directory: {}\n", diagnostics.paths.cwd));
    if let Some(ref home) = diagnostics.paths.home {
        output.push_str(&format!("- Home: {}\n", home));
    }
    output.push_str(&format!("- Temp Directory: {}\n", diagnostics.paths.temp_dir));
    if let Some(ref store) = diagnostics.paths.store_path {
        output.push_str(&format!("- Store Path: {}\n", store));
    }

    output.push_str("\n### Daemon Status\n");
    output.push_str(&format!("- Running: {}\n", diagnostics.daemon.running));
    if let Some(pid) = diagnostics.daemon.pid {
        output.push_str(&format!("- PID: {}\n", pid));
    }
    if let Some(port) = diagnostics.daemon.port {
        output.push_str(&format!("- Port: {}\n", port));
    }

    output.push_str("\n### Store Information\n");
    output.push_str(&format!("- Path: {}\n", diagnostics.store.path));
    output.push_str(&format!("- Exists: {}\n", diagnostics.store.exists));
    if let Some(size) = diagnostics.store.size_bytes {
        output.push_str(&format!("- Size: {} bytes ({:.2} MB)\n", size, size as f64 / 1_048_576.0));
    }

    if !diagnostics.logs.worker_log.is_empty() {
        output.push_str("\n### Recent Worker Logs\n```\n");
        for line in &diagnostics.logs.worker_log {
            output.push_str(line);
            output.push('\n');
        }
        output.push_str("```\n");
    }

    if !diagnostics.logs.error_log.is_empty() {
        output.push_str("\n### Recent Error Logs\n```\n");
        for line in &diagnostics.logs.error_log {
            output.push_str(line);
            output.push('\n');
        }
        output.push_str("```\n");
    }

    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collect_diagnostics() {
        let diagnostics = collect_diagnostics(Some("./test.cmem"));
        assert!(!diagnostics.versions.claudemem.is_empty());
        assert!(!diagnostics.platform.os.is_empty());
    }

    #[test]
    fn test_format_diagnostics() {
        let diagnostics = collect_diagnostics(None);
        let formatted = format_diagnostics(&diagnostics);
        assert!(formatted.contains("System Information"));
        assert!(formatted.contains("Versions"));
    }
}
