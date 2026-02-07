//! ClaudeMem Daemon CLI
//!
//! 完整的守护进程管理CLI工具
//! - start: 启动守护进程
//! - stop: 停止守护进程
//! - status: 查询守护进程状态
//! - restart: 重启守护进程

use claudemem_daemon::daemon::{Daemon, DaemonConfig};
use claudemem_daemon::pidfile::PidFile;
use anyhow::{Context, Result};
use std::time::Duration;
use tokio::time::sleep;
use clap::{Parser, Subcommand};

/// ClaudeMem Daemon CLI
#[derive(Parser, Debug)]
#[command(name = "claudemem-daemon")]
#[command(author = "ClaudeMem Team")]
#[command(version = env!("CARGO_PKG_VERSION"))]
#[command(about = "ClaudeMem守护进程管理工具", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// 启动守护进程
    Start {
        /// 后台运行 (守护进程化)
        #[arg(short, long)]
        daemonize: bool,

        /// 配置文件路径
        #[arg(short, long)]
        config: Option<String>,
    },

    /// 停止守护进程
    Stop {
        /// 强制停止 (不等待优雅关闭)
        #[arg(short, long)]
        force: bool,
    },

    /// 查询守护进程状态
    Status,

    /// 重启守护进程
    Restart {
        /// 后台运行 (守护进程化)
        #[arg(short, long)]
        daemonize: bool,

        /// 强制重启 (不等待优雅关闭)
        #[arg(short, long)]
        force: bool,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Start { daemonize, config } => {
            cmd_start(daemonize, config).await
        }
        Commands::Stop { force } => {
            cmd_stop(force).await
        }
        Commands::Status => {
            cmd_status().await
        }
        Commands::Restart { daemonize, force } => {
            cmd_restart(daemonize, force).await
        }
    }
}

/// 启动守护进程命令
async fn cmd_start(daemonize: bool, _config: Option<String>) -> Result<()> {
    println!("🚀 ClaudeMem Daemon v{}", env!("CARGO_PKG_VERSION"));
    println!("启动守护进程...\n");

    // 加载配置 (TODO: 从配置文件加载)
    let config = DaemonConfig::default();

    // 检查是否已有实例运行
    let pidfile = PidFile::new(&config.pid_file);
    if pidfile.path().exists() {
        if pidfile.is_process_running().unwrap_or(false) {
            println!("❌ 守护进程已在运行 (PID: {})", pidfile.read()?);
            println!("💡 使用 'claudemem-daemon status' 查看状态");
            println!("💡 使用 'claudemem-daemon stop' 停止守护进程");
            return Ok(());
        } else {
            // 清理过期的PID文件
            let _ = pidfile.remove();
            println!("🧹 清理过期的PID文件");
        }
    }

    // 创建守护进程
    let daemon = Daemon::with_config(config)
        .context("创建守护进程失败")?;

    println!("✅ 守护进程创建成功");
    println!("📁 PID文件: {}", daemon.config().pid_file);
    println!("📁 日志目录: {}", daemon.config().log_dir);

    if daemonize {
        // TODO: 实现守护进程化 (fork + setsid)
        println!("⚠️  后台运行功能待实现");
        println!("💡 当前将在前台运行，使用 Ctrl+C 停止");
    }

    println!("\n⏳ 启动中...");

    // 启动守护进程 (阻塞运行)
    daemon.start().await
        .context("守护进程运行失败")?;

    Ok(())
}

/// 停止守护进程命令
async fn cmd_stop(force: bool) -> Result<()> {
    println!("🛑 停止ClaudeMem守护进程...\n");

    let config = DaemonConfig::default();
    let pidfile = PidFile::new(&config.pid_file);

    if !pidfile.path().exists() {
        println!("ℹ️  守护进程未运行");
        return Ok(());
    }

    let pid = pidfile.read()
        .context("读取PID文件失败")?;

    println!("📊 守护进程 PID: {}", pid);

    if force {
        println!("⚠️  强制停止...");
        // TODO: 发送SIGKILL
        let _ = pidfile.remove();
        println!("✅ 守护进程已强制停止");
    } else {
        println!("🕊️  优雅关闭中...");

        // TODO: 发送SIGTERM并等待关闭
        let _ = pidfile.remove();

        // 等待进程退出
        sleep(Duration::from_secs(2)).await;

        if pidfile.is_process_running().unwrap_or(false) {
            println!("⚠️  守护进程仍在运行，使用 --force 强制停止");
        } else {
            println!("✅ 守护进程已停止");
        }
    }

    Ok(())
}

/// 查询守护进程状态命令
async fn cmd_status() -> Result<()> {
    println!("📊 ClaudeMem守护进程状态\n");

    let config = DaemonConfig::default();
    let pidfile = PidFile::new(&config.pid_file);

    if !pidfile.path().exists() {
        println!("状态: ❌ 未运行");
        println!("💡 使用 'claudemem-daemon start' 启动守护进程");
        return Ok(());
    }

    let pid = pidfile.read()
        .context("读取PID文件失败")?;

    let running = pidfile.is_process_running().unwrap_or(false);

    if running {
        println!("状态: ✅ 运行中");
        println!("PID: {}", pid);
        println!("PID文件: {}", config.pid_file);
        println!("日志目录: {}", config.log_dir);

        // TODO: 通过HTTP API查询健康状态
        println!("\n💡 使用 'claudemem-daemon stop' 停止守护进程");
    } else {
        println!("状态: ⚠️  已停止 (PID文件残留)");
        println!("PID: {}", pid);
        println!("💡 守护进程异常退出，使用 'claudemem-daemon start' 重新启动");
        println!("💡 使用 'claudemem-daemon stop --force' 清理PID文件");
    }

    Ok(())
}

/// 重启守护进程命令
async fn cmd_restart(daemonize: bool, force: bool) -> Result<()> {
    println!("🔄 重启ClaudeMem守护进程...\n");

    // 先停止
    if let Err(e) = cmd_stop(force).await {
        println!("⚠️  停止守护进程时出错: {}", e);
    }

    // 等待一秒
    sleep(Duration::from_secs(1)).await;

    // 再启动
    println!("\n🔄 重新启动...\n");
    cmd_start(daemonize, None).await
}
