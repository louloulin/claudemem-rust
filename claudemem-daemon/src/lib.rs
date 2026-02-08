//! ClaudeMem Daemon - 后台守护进程管理
//!
//! 提供长期运行的后台服务,包括:
//! - 进程生命周期管理
//! - 优雅关闭和信号处理
//! - 健康检查和监控
//! - 日志管理和轮转
//! - PID文件管理

pub mod config;
pub mod daemon;
pub mod error;
pub mod health;
pub mod pidfile;
pub mod signal;

pub use config::{ConfigFile, ConfigLoader};
pub use daemon::Daemon;
pub use error::{DaemonError, DaemonResult};
pub use health::HealthChecker;
pub use pidfile::PidFile;
pub use signal::SignalHandler;

/// ClaudeMem守护进程版本
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// 默认配置值
pub mod defaults {
    /// 默认优雅关闭超时(秒)
    pub const DEFAULT_SHUTDOWN_TIMEOUT_SECS: u64 = 30;

    /// 默认健康检查间隔(秒)
    pub const DEFAULT_HEALTH_CHECK_INTERVAL_SECS: u64 = 10;

    /// 默认PID文件路径
    pub const DEFAULT_PID_FILE: &str = "/tmp/claudemem-daemon.pid";

    /// 默认日志目录
    pub const DEFAULT_LOG_DIR: &str = "/tmp/claudemem-logs";

    /// 默认日志前缀
    pub const DEFAULT_LOG_PREFIX: &str = "claudemem";
}
