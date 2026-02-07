//! 健康检查
//!
//! 提供守护进程健康检查功能:
//! - 心跳检测
//! - 资源监控
//! - 进程状态查询

use crate::error::{DaemonError, DaemonResult};
use std::time::Duration;
use sysinfo::System;
use tokio::time::interval;
use tracing::{debug, warn};

/// 健康状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthStatus {
    /// 健康
    Healthy,

    /// 降级服务
    Degraded,

    /// 不健康
    Unhealthy,
}

/// 健康检查统计
#[derive(Debug, Clone)]
pub struct HealthStats {
    /// 进程ID
    pub pid: u32,

    /// 内存使用量 (字节)
    pub memory_usage: u64,

    /// CPU使用率 (0.0-1.0)
    pub cpu_usage: f32,

    /// 运行时间 (秒)
    pub uptime_secs: u64,

    /// 健康状态
    pub status: HealthStatus,
}

/// 健康检查器
pub struct HealthChecker {
    system: System,
    pid: u32,
    start_time: std::time::Instant,
}

impl HealthChecker {
    /// 创建新的健康检查器
    pub fn new() -> Self {
        let mut system = System::new_all();
        system.refresh_all();

        Self {
            system,
            pid: std::process::id(),
            start_time: std::time::Instant::now(),
        }
    }

    /// 执行健康检查
    pub fn check(&mut self) -> DaemonResult<HealthStats> {
        // 刷新系统信息
        self.system.refresh_all();

        // 查找当前进程
        let pid = sysinfo::Pid::from(self.pid as usize);
        let process = self
            .system
            .process(pid)
            .ok_or_else(|| DaemonError::HealthCheck(format!("Process {} not found", self.pid)))?;

        // 获取资源使用情况
        let memory_usage = process.memory();
        let cpu_usage = process.cpu_usage();

        // 计算运行时间
        let uptime_secs = self.start_time.elapsed().as_secs();

        // 判断健康状态
        let status = self.evaluate_health(memory_usage, cpu_usage);

        let stats = HealthStats {
            pid: self.pid,
            memory_usage,
            cpu_usage: cpu_usage / 100.0,
            uptime_secs,
            status,
        };

        debug!("Health check: {:?}", stats);

        Ok(stats)
    }

    /// 评估健康状态
    fn evaluate_health(&self, memory: u64, cpu: f32) -> HealthStatus {
        const MAX_MEMORY_MB: u64 = 1024; // 1GB
        const MAX_CPU_RATIO: f32 = 0.95; // 95%

        let memory_mb = memory / (1024 * 1024);
        let cpu_ratio = cpu / 100.0;

        if memory_mb > MAX_MEMORY_MB || cpu_ratio > MAX_CPU_RATIO {
            warn!(
                "High resource usage: memory={}MB, cpu={:.1}%",
                memory_mb, cpu_ratio
            );
            HealthStatus::Unhealthy
        } else if memory_mb > MAX_MEMORY_MB / 2 || cpu_ratio > MAX_CPU_RATIO / 2.0 {
            HealthStatus::Degraded
        } else {
            HealthStatus::Healthy
        }
    }

    /// 启动定期健康检查
    pub async fn run_periodic(&mut self, interval_secs: u64) -> DaemonResult<()> {
        let mut timer = interval(Duration::from_secs(interval_secs));

        loop {
            timer.tick().await;

            match self.check() {
                Ok(stats) => {
                    debug!("Periodic health check: {:?}", stats);
                }
                Err(e) => {
                    warn!("Health check failed: {}", e);
                }
            }
        }
    }

    /// 获取进程ID
    pub fn pid(&self) -> u32 {
        self.pid
    }

    /// 获取运行时间
    pub fn uptime(&self) -> Duration {
        self.start_time.elapsed()
    }
}

impl Default for HealthChecker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health_check() {
        let mut checker = HealthChecker::new();

        let stats = checker.check().unwrap();

        assert_eq!(stats.pid, std::process::id());
        assert!(stats.status == HealthStatus::Healthy || stats.status == HealthStatus::Degraded);
        assert!(stats.uptime_secs < 10); // 应该在测试开始后很短时间内
    }

    #[test]
    fn test_uptime() {
        let checker = HealthChecker::new();

        std::thread::sleep(Duration::from_millis(100));

        let uptime = checker.uptime();
        assert!(uptime.as_millis() >= 100);
    }
}
