//! ClaudeMem Daemon CLI
//!
//! 简单的守护进程管理CLI工具

use anyhow::Result;
use claudemem_daemon::daemon::{Daemon, DaemonConfig};

#[tokio::main]
async fn main() -> Result<()> {
    // 初始化日志
    tracing_subscriber::fmt()
        .with_target(true)
        .with_thread_ids(true)
        .init();

    println!("ClaudeMem Daemon v{}", claudemem_daemon::VERSION);
    println!("Starting daemon...\n");

    // 使用默认配置创建daemon
    let config = DaemonConfig::default();
    let daemon = Daemon::with_config(config)?;

    // 启动守护进程
    daemon.start().await?;

    Ok(())
}
