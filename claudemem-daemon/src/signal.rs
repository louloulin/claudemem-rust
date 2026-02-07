//! 信号处理
//!
//! 处理Unix信号,实现优雅关闭:
//! - SIGTERM: 优雅关闭
//! - SIGINT: 中断处理
//! - SIGHUP: 配置重载
//! - SIGCHLD: 子进程状态

use crate::error::{DaemonError, DaemonResult};
use tokio::sync::broadcast;
use tracing::{info, warn};

/// 守护进程信号
#[derive(Debug, Clone, Copy)]
pub enum DaemonSignal {
    /// 停止信号 (SIGTERM, SIGINT)
    Stop,

    /// 重载配置 (SIGHUP)
    Reload,

    /// 子进程状态变化 (SIGCHLD)
    ChildExited,
}

/// 信号处理器
#[derive(Clone)]
pub struct SignalHandler {
    pub(crate) tx: broadcast::Sender<DaemonSignal>,
}

impl SignalHandler {
    /// 创建新的信号处理器
    pub fn new() -> DaemonResult<Self> {
        let (tx, _) = broadcast::channel(32);

        Ok(Self { tx })
    }

    /// 订阅信号
    pub fn subscribe(&self) -> broadcast::Receiver<DaemonSignal> {
        self.tx.subscribe()
    }

    /// 启动信号监听
    #[cfg(unix)]
    pub async fn run(&self) -> DaemonResult<()> {
        use tokio::signal::unix::{signal, SignalKind};

        let mut sigterm = signal(SignalKind::terminate())
            .map_err(|e| DaemonError::Signal(format!("Failed to setup SIGTERM: {}", e)))?;
        let mut sigint = signal(SignalKind::interrupt())
            .map_err(|e| DaemonError::Signal(format!("Failed to setup SIGINT: {}", e)))?;
        let mut sighup = signal(SignalKind::hangup())
            .map_err(|e| DaemonError::Signal(format!("Failed to setup SIGHUP: {}", e)))?;
        let mut sigchld = signal(SignalKind::child())
            .map_err(|e| DaemonError::Signal(format!("Failed to setup SIGCHLD: {}", e)))?;

        loop {
            tokio::select! {
                Some(_) = sigterm.recv() => {
                    info!("Received SIGTERM, initiating graceful shutdown");
                    if let Err(e) = self.tx.send(DaemonSignal::Stop) {
                        warn!("Failed to send Stop signal: {}", e);
                    }
                    break;
                }
                Some(_) = sigint.recv() => {
                    info!("Received SIGINT, initiating graceful shutdown");
                    if let Err(e) = self.tx.send(DaemonSignal::Stop) {
                        warn!("Failed to send Stop signal: {}", e);
                    }
                    break;
                }
                Some(_) = sighup.recv() => {
                    info!("Received SIGHUP, reloading configuration");
                    if let Err(e) = self.tx.send(DaemonSignal::Reload) {
                        warn!("Failed to send Reload signal: {}", e);
                    }
                }
                Some(_) = sigchld.recv() => {
                    info!("Received SIGCHLD, child process exited");
                    if let Err(e) = self.tx.send(DaemonSignal::ChildExited) {
                        warn!("Failed to send ChildExited signal: {}", e);
                    }
                }
            }
        }

        Ok(())
    }

    /// 启动信号监听 (非Unix平台)
    #[cfg(not(unix))]
    pub async fn run(&self) -> DaemonResult<()> {
        use tokio::signal::ctrl_c;

        // 非Unix平台只监听Ctrl+C
        match ctrl_c().await {
            Ok(()) => {
                info!("Received Ctrl+C, initiating graceful shutdown");
                self.tx.send(DaemonSignal::Stop).map_err(|e| {
                    DaemonError::Signal(format!("Failed to send Stop signal: {}", e))
                })?;
            }
            Err(e) => {
                return Err(DaemonError::Signal(format!(
                    "Failed to listen for Ctrl+C: {}",
                    e
                )));
            }
        }

        Ok(())
    }
}

impl Default for SignalHandler {
    fn default() -> Self {
        Self::new().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::{sleep, Duration};

    #[tokio::test]
    async fn test_signal_broadcast() {
        let handler = SignalHandler::new().unwrap();
        let mut rx = handler.subscribe();

        // 发送停止信号
        handler.tx.send(DaemonSignal::Stop).unwrap();

        // 接收信号
        let signal = rx.recv().await.unwrap();
        assert!(matches!(signal, DaemonSignal::Stop));
    }

    #[tokio::test]
    async fn test_multiple_subscribers() {
        let handler = SignalHandler::new().unwrap();
        let mut rx1 = handler.subscribe();
        let mut rx2 = handler.subscribe();

        handler.tx.send(DaemonSignal::Reload).unwrap();

        let sig1 = rx1.recv().await.unwrap();
        let sig2 = rx2.recv().await.unwrap();

        assert!(matches!(sig1, DaemonSignal::Reload));
        assert!(matches!(sig2, DaemonSignal::Reload));
    }
}
