//! 守护进程错误类型

use thiserror::Error;

/// 守护进程错误
#[derive(Error, Debug)]
pub enum DaemonError {
    /// PID文件错误
    #[error("PID file error: {0}")]
    PidFile(String),

    /// 信号处理错误
    #[error("Signal handling error: {0}")]
    Signal(String),

    /// 进程启动错误
    #[error("Process startup failed: {0}")]
    Startup(String),

    /// 进程关闭错误
    #[error("Process shutdown failed: {0}")]
    Shutdown(String),

    /// 健康检查错误
    #[error("Health check failed: {0}")]
    HealthCheck(String),

    /// 日志配置错误
    #[error("Logging configuration error: {0}")]
    Logging(String),

    /// 配置文件错误
    #[error("Configuration error: {0}")]
    Config(String),

    /// IO错误
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// 其他错误
    #[error("Daemon error: {0}")]
    Other(String),
}

/// 守护进程结果类型
pub type DaemonResult<T> = Result<T, DaemonError>;
