//! Lifecycle management via FFI
//!
//! Daemon start/stop and health check operations.

use crate::types::HealthStatus;
use napi_derive::napi;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// Global daemon state using const initialization
static DAEMON_STATE: DaemonState = DaemonState::new();

struct DaemonState {
    running: AtomicBool,
    start_time: AtomicU64,
}

impl DaemonState {
    const fn new() -> Self {
        Self {
            running: AtomicBool::new(false),
            start_time: AtomicU64::new(0),
        }
    }
}

/// Start the ClaudeMem daemon
///
/// Returns the process ID (mock for now, actual implementation would spawn process)
#[napi]
pub async fn start_daemon(config_path: String) -> napi::Result<u32> {
    tracing::info!("FFI: start_daemon called with config_path={}", config_path);

    // Check if already running
    if DAEMON_STATE.running.load(Ordering::Relaxed) {
        return Err(napi::Error::from_reason(
            "Daemon is already running".to_string(),
        ));
    }

    // TODO: Actual implementation would:
    // 1. Load config from config_path
    // 2. Initialize MemStore
    // 3. Start HTTP server
    // 4. Return actual PID

    // Set running state
    DAEMON_STATE.running.store(true, Ordering::Relaxed);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    DAEMON_STATE.start_time.store(now, Ordering::Relaxed);

    // Mock PID (in real implementation, this would be actual process ID)
    Ok(12345)
}

/// Stop the ClaudeMem daemon
///
/// Stops the daemon process identified by PID
#[napi]
pub async fn stop_daemon(pid: u32) -> napi::Result<()> {
    tracing::info!("FFI: stop_daemon called with pid={}", pid);

    // Check if running
    if !DAEMON_STATE.running.load(Ordering::Relaxed) {
        return Err(napi::Error::from_reason(
            "Daemon is not running".to_string(),
        ));
    }

    // TODO: Actual implementation would:
    // 1. Verify PID matches our daemon
    // 2. Gracefully shutdown HTTP server
    // 3. Flush WAL
    // 4. Close MemStore

    // Clear running state
    DAEMON_STATE.running.store(false, Ordering::Relaxed);
    DAEMON_STATE.start_time.store(0, Ordering::Relaxed);

    Ok(())
}

/// Check daemon health
///
/// Returns health status including uptime and statistics
#[napi]
pub async fn health_check() -> napi::Result<HealthStatus> {
    tracing::info!("FFI: health_check called");

    let is_running = DAEMON_STATE.running.load(Ordering::Relaxed);

    if !is_running {
        return Ok(HealthStatus {
            is_healthy: false,
            uptime: 0,
            active_sessions: 0,
            total_memories: 0,
        });
    }

    let start_time = DAEMON_STATE.start_time.load(Ordering::Relaxed);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let uptime = now.saturating_sub(start_time);

    // TODO: Actual implementation would query real statistics
    Ok(HealthStatus {
        is_healthy: true,
        uptime: uptime as i64, // Convert to i64 for napi compatibility
        active_sessions: 1,    // Mock
        total_memories: 42,    // Mock
    })
}
