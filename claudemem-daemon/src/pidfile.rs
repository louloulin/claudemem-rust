//! PID文件管理
//!
//! 管理守护进程的PID文件,用于:
//! - 防止重复启动
//! - 进程状态查询
//! - 优雅关闭

use crate::error::{DaemonError, DaemonResult};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

/// PID文件管理器
pub struct PidFile {
    path: PathBuf,
}

impl PidFile {
    /// 创建新的PID文件管理器
    pub fn new<P: AsRef<Path>>(path: P) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
        }
    }

    /// 使用默认路径创建PID文件管理器
    pub fn default_path() -> Self {
        Self::new(crate::defaults::DEFAULT_PID_FILE)
    }

    /// 写入当前进程PID
    pub fn write(&self) -> DaemonResult<()> {
        let pid = std::process::id();
        let mut file = File::create(&self.path)
            .map_err(|e| DaemonError::PidFile(format!("Failed to create PID file: {}", e)))?;

        writeln!(file, "{}", pid)
            .map_err(|e| DaemonError::PidFile(format!("Failed to write PID: {}", e)))?;

        tracing::info!("PID file created: {} (PID: {})", self.path.display(), pid);
        Ok(())
    }

    /// 读取PID文件中的进程ID
    pub fn read(&self) -> DaemonResult<u32> {
        let content = fs::read_to_string(&self.path)
            .map_err(|e| DaemonError::PidFile(format!("Failed to read PID file: {}", e)))?;

        let pid = content
            .trim()
            .parse::<u32>()
            .map_err(|e| DaemonError::PidFile(format!("Invalid PID in file: {}", e)))?;

        Ok(pid)
    }

    /// 检查进程是否仍在运行
    pub fn is_process_running(&self) -> DaemonResult<bool> {
        let _pid = self.read()?;

        // 简化实现:检查/proc/{pid}目录(Linux)或使用sysinfo
        #[cfg(unix)]
        {
            // 尝试检查 /proc/{pid} 是否存在 (仅Linux)
            if cfg!(target_os = "linux") {
                let proc_path = format!("/proc/{}", _pid);
                return Ok(std::path::Path::new(&proc_path).exists());
            }

            // 其他Unix系统,使用sysinfo检查
            use sysinfo::{Pid, System};
            let mut system = System::new();
            system.refresh_processes();
            Ok(system.process(Pid::from(_pid as usize)).is_some())
        }

        #[cfg(not(unix))]
        {
            // 非Unix系统,简单检查PID文件是否存在
            Ok(self.path.exists())
        }
    }

    /// 删除PID文件
    pub fn remove(&self) -> DaemonResult<()> {
        fs::remove_file(&self.path)
            .map_err(|e| DaemonError::PidFile(format!("Failed to remove PID file: {}", e)))?;

        tracing::info!("PID file removed: {}", self.path.display());
        Ok(())
    }

    /// 获取PID文件路径
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for PidFile {
    fn drop(&mut self) {
        // 尝试删除PID文件,但不panic如果失败
        if let Err(e) = self.remove() {
            tracing::warn!("Failed to remove PID file on drop: {}", e);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn test_write_and_read_pid() {
        let temp_file = NamedTempFile::new().unwrap();
        let pidfile = PidFile::new(temp_file.path());

        pidfile.write().unwrap();
        let pid = pidfile.read().unwrap();

        assert_eq!(pid, std::process::id());
    }

    #[test]
    fn test_nonexistent_pid_file() {
        let pidfile = PidFile::new("/nonexistent/path/pidfile");
        assert!(pidfile.read().is_err());
    }
}
