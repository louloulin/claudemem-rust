//! Daemon command implementation
//!
//! Provides CLI commands for managing the ClaudeMem daemon process.

use claudemem_daemon::{daemon::DaemonConfig, Daemon, PidFile};
use std::path::Path;
use tracing::info;

/// Start the daemon (blocking - for CLI use)
pub fn daemon_start(store: String, pidfile: String, log_dir: String) -> anyhow::Result<()> {
    println!("🚀 Starting ClaudeMem Daemon");
    println!("💾 Store: {}", store);
    println!("📋 PID file: {}", pidfile);
    println!("📁 Log directory: {}", log_dir);

    // Create log directory if it doesn't exist
    let log_path = Path::new(&log_dir);
    if !log_path.exists() {
        std::fs::create_dir_all(log_path)?;
        info!("Created log directory: {}", log_dir);
    }

    // Configure daemon
    let config = DaemonConfig {
        pid_file: pidfile.clone(),
        log_dir: log_dir.clone(),
        log_prefix: "claudemem".to_string(),
        ..Default::default()
    };

    // Create daemon runtime
    let rt = tokio::runtime::Runtime::new()?;

    // Start the daemon (this will block)
    let daemon = Daemon::with_config(config)?;
    println!("✅ Daemon initialized successfully");
    println!("📋 PID file: {}", pidfile);
    println!("\nDaemon is running. Press Ctrl+C to stop.");
    println!("\nTo stop from another terminal, run:");
    println!("  claudemem daemon-stop --pidfile {}", pidfile);

    // Run the daemon (this blocks until shutdown signal)
    rt.block_on(daemon.start())?;

    Ok(())
}

/// Start the daemon asynchronously (for testing/integration)
pub async fn daemon_start_async(
    _store: String,
    pidfile: String,
    log_dir: String,
) -> anyhow::Result<()> {
    // Create log directory if it doesn't exist
    let log_path = Path::new(&log_dir);
    if !log_path.exists() {
        std::fs::create_dir_all(log_path)?;
        info!("Created log directory: {}", log_dir);
    }

    // Configure daemon
    let config = DaemonConfig {
        pid_file: pidfile.clone(),
        log_dir: log_dir.clone(),
        log_prefix: "claudemem".to_string(),
        ..Default::default()
    };

    // Start the daemon asynchronously
    let daemon = Daemon::with_config(config)?;

    // Run the daemon
    daemon.start().await?;

    Ok(())
}

/// Stop the daemon
pub fn daemon_stop(pidfile: String) -> anyhow::Result<()> {
    println!("🛑 Stopping ClaudeMem Daemon");
    println!("📋 PID file: {}", pidfile);

    let pidfile_path = Path::new(&pidfile);

    if !pidfile_path.exists() {
        println!("⚠️  PID file not found: {}", pidfile);
        println!("The daemon may not be running");
        return Ok(());
    }

    // Use PidFile to read and check process
    let pidfile_obj = PidFile::new(&pidfile);
    let pid = pidfile_obj.read()?;

    if pidfile_obj.is_process_running().unwrap_or(false) {
        println!("📋 Process ID: {}", pid);
        println!("⏳ Sending termination signal...");

        // Try graceful shutdown using the platform's tools
        #[cfg(unix)]
        {
            let status = std::process::Command::new("kill")
                .args(["-SIGTERM", &pid.to_string()])
                .status()?;

            if status.success() {
                println!("✅ SIGTERM sent to process {}", pid);

                // Wait up to 5 seconds for graceful shutdown
                for i in 0..50 {
                    std::thread::sleep(std::time::Duration::from_millis(100));
                    if !pidfile_obj.is_process_running().unwrap_or(true) {
                        println!("✅ Daemon stopped gracefully");
                        let _ = pidfile_obj.remove();
                        return Ok(());
                    }
                    if i % 10 == 0 {
                        println!("⏳ Waiting... ({}/5s)", i / 10);
                    }
                }

                println!("⚠️  Force killing process");
                let _ = std::process::Command::new("kill")
                    .args(["-SIGKILL", &pid.to_string()])
                    .status();
            }
        }

        #[cfg(windows)]
        {
            let status = std::process::Command::new("taskkill")
                .args(["/PID", &pid.to_string(), "/T"])
                .status()?;

            if status.success() {
                println!("✅ Process terminated");
            }
        }
    } else {
        println!("⚠️  Process {} is not running (stale PID file)", pid);
    }

    // Clean up PID file
    let _ = pidfile_obj.remove();
    println!("🗑️  PID file removed");

    Ok(())
}

/// Check daemon status
pub fn daemon_status(pidfile: String) -> anyhow::Result<()> {
    println!("📊 ClaudeMem Daemon Status");
    println!("📋 PID file: {}", pidfile);

    let pidfile_path = Path::new(&pidfile);

    if !pidfile_path.exists() {
        println!("❌ Daemon is not running (no PID file)");
        return Ok(());
    }

    // Use PidFile to read and check process
    let pidfile_obj = PidFile::new(&pidfile);
    let pid = pidfile_obj.read()?;

    println!("📋 Process ID: {}", pid);

    if pidfile_obj.is_process_running().unwrap_or(false) {
        println!("✅ Daemon is running");
        println!("💚 Health: Unknown (health check endpoint not implemented)");
    } else {
        println!("❌ Daemon is not running (stale PID file)");
        println!("💡 Remove the PID file with: rm {}", pidfile);
    }

    Ok(())
}

