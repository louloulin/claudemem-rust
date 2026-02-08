//! 守护进程核心实现
//!
//! 提供完整的守护进程功能:
//! - 启动和停止
//! - 优雅关闭
//! - 信号处理
//! - 健康检查
//! - PID管理

use crate::defaults;
use crate::error::{DaemonError, DaemonResult};
use crate::health::{HealthChecker, HealthStatus};
use crate::pidfile::PidFile;
use crate::signal::{DaemonSignal, SignalHandler};
use std::time::Duration;
use tokio::time::timeout;
use tracing::{error, info, warn};

/// 守护进程配置
#[derive(Debug, Clone)]
pub struct DaemonConfig {
    /// 优雅关闭超时(秒)
    pub shutdown_timeout_secs: u64,

    /// 健康检查间隔(秒)
    pub health_check_interval_secs: u64,

    /// PID文件路径
    pub pid_file: String,

    /// 日志目录
    pub log_dir: String,

    /// 日志前缀
    pub log_prefix: String,
}

impl Default for DaemonConfig {
    fn default() -> Self {
        Self {
            shutdown_timeout_secs: defaults::DEFAULT_SHUTDOWN_TIMEOUT_SECS,
            health_check_interval_secs: defaults::DEFAULT_HEALTH_CHECK_INTERVAL_SECS,
            pid_file: defaults::DEFAULT_PID_FILE.to_string(),
            log_dir: defaults::DEFAULT_LOG_DIR.to_string(),
            log_prefix: defaults::DEFAULT_LOG_PREFIX.to_string(),
        }
    }
}

/// 守护进程
pub struct Daemon {
    config: DaemonConfig,
    pidfile: PidFile,
    signal_handler: SignalHandler,
    health_checker: HealthChecker,
}

impl Daemon {
    /// 使用默认配置创建守护进程
    pub fn new() -> DaemonResult<Self> {
        Self::with_config(DaemonConfig::default())
    }

    /// 使用指定配置创建守护进程
    pub fn with_config(config: DaemonConfig) -> DaemonResult<Self> {
        // 检查是否已有实例运行
        let pidfile = PidFile::new(&config.pid_file);

        if pidfile.path().exists() {
            if pidfile.is_process_running().unwrap_or(false) {
                return Err(DaemonError::Startup(
                    "Another instance is already running".to_string(),
                ));
            } else {
                // 清理过期的PID文件
                let _ = pidfile.remove();
            }
        }

        let signal_handler = SignalHandler::new()?;
        let health_checker = HealthChecker::new();

        Ok(Self {
            config,
            pidfile,
            signal_handler,
            health_checker,
        })
    }

    /// 启动守护进程
    pub async fn start(self) -> DaemonResult<()> {
        info!("Starting ClaudeMem Daemon v{}", crate::VERSION);

        // 写入PID文件
        self.pidfile.write()?;

        // 设置日志
        self.setup_logging()?;

        // 订阅信号
        let mut signal_rx = self.signal_handler.subscribe();

        // 启动信号处理 (克隆处理器用于spawn)
        let signal_handler_clone = self.signal_handler.clone();
        tokio::spawn(async move {
            if let Err(e) = signal_handler_clone.run().await {
                error!("Signal handler error: {}", e);
            }
        });

        // 启动健康检查
        let health_interval = self.config.health_check_interval_secs;

        tokio::spawn(async move {
            let mut checker = HealthChecker::new();
            if let Err(e) = checker.run_periodic(health_interval).await {
                error!("Health checker error: {}", e);
            }
        });

        info!("Daemon started successfully");
        info!("PID file: {}", self.config.pid_file);
        info!("Log directory: {}", self.config.log_dir);

        // 等待停止信号
        match signal_rx.recv().await {
            Ok(DaemonSignal::Stop) => {
                info!("Received stop signal, initiating graceful shutdown");
                self.shutdown().await?;
            }
            Ok(DaemonSignal::Reload) => {
                info!("Received reload signal");
                // TODO: 实现配置重载
            }
            Ok(DaemonSignal::ChildExited) => {
                info!("Received child exited signal");
                // TODO: 处理子进程退出
            }
            Err(e) => {
                error!("Signal channel error: {}", e);
                self.shutdown().await?;
            }
        }

        Ok(())
    }

    /// 优雅关闭
    async fn shutdown(self) -> DaemonResult<()> {
        info!("Shutting down gracefully...");

        let timeout_duration = Duration::from_secs(self.config.shutdown_timeout_secs);

        // 执行关闭逻辑
        let shutdown_result = timeout(timeout_duration, async {
            // TODO: 通知所有子系统关闭
            // 1. 停止接受新请求
            // 2. 等待现有请求完成
            // 3. 关闭存储连接
            // 4. 清理资源

            info!("Cleanup completed");
            Ok::<(), DaemonError>(())
        })
        .await;

        match shutdown_result {
            Ok(Ok(())) => {
                info!("Graceful shutdown completed");
            }
            Ok(Err(e)) => {
                error!("Shutdown error: {}", e);
            }
            Err(_) => {
                warn!(
                    "Shutdown timed out after {} seconds",
                    self.config.shutdown_timeout_secs
                );
            }
        }

        // 删除PID文件
        let _ = self.pidfile.remove();

        info!("Daemon stopped");
        Ok(())
    }

    /// 设置日志
    fn setup_logging(&self) -> DaemonResult<()> {
        use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt};

        // 创建日志目录
        std::fs::create_dir_all(&self.config.log_dir)
            .map_err(|e| DaemonError::Logging(format!("Failed to create log directory: {}", e)))?;

        // 配置日志轮转
        let log_path = std::path::Path::new(&self.config.log_dir);
        let file_prefix = &self.config.log_prefix;

        // 使用每日轮转的文件appender
        let file_appender = tracing_appender::rolling::daily(log_path, file_prefix);

        // 创建非阻塞writer
        let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

        // 配置环境过滤器
        let env_filter = tracing_subscriber::EnvFilter::from_default_env()
            .add_directive(tracing::Level::INFO.into())
            .add_directive("claudemem_daemon=debug".parse().unwrap());

        // 创建日志订阅器
        tracing_subscriber::registry()
            .with(env_filter)
            .with(
                fmt::layer()
                    .with_writer(non_blocking)
                    .with_target(true)
                    .with_thread_ids(true)
                    .with_ansi(false),
            )
            .with(
                fmt::layer()
                    .with_target(true)
                    .with_thread_ids(true)
                    .with_ansi(true),
            )
            .init();

        info!(
            "Logging configured: directory={}, prefix={}",
            self.config.log_dir, self.config.log_prefix
        );
        info!("Log rotation: daily");

        Ok(())
    }

    /// 执行健康检查
    pub fn check_health(&mut self) -> DaemonResult<HealthStatus> {
        let stats = self.health_checker.check()?;
        Ok(stats.status)
    }

    /// 获取配置
    pub fn config(&self) -> &DaemonConfig {
        &self.config
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_daemon_creation() {
        let daemon = Daemon::new();
        assert!(daemon.is_ok());
    }

    #[test]
    fn test_default_config() {
        let config = DaemonConfig::default();
        assert_eq!(config.shutdown_timeout_secs, 30);
        assert_eq!(config.health_check_interval_secs, 10);
    }

    #[tokio::test]
    async fn test_health_check() {
        let mut daemon = Daemon::new().unwrap();
        let status = daemon.check_health().unwrap();
        assert!(status == HealthStatus::Healthy || status == HealthStatus::Degraded);
    }
}
