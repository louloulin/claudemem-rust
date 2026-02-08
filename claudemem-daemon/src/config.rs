//! 配置文件支持
//!
//! 支持从YAML/TOML文件加载守护进程配置

use crate::daemon::DaemonConfig;
use crate::error::{DaemonError, DaemonResult};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::fs;

/// 配置文件结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigFile {
    /// 守护进程配置
    pub daemon: DaemonConfigFile,

    /// 日志配置
    pub logging: LoggingConfigFile,

    /// API服务器配置
    pub api: Option<ApiConfigFile>,
}

/// 守护进程配置段
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DaemonConfigFile {
    /// 优雅关闭超时(秒)
    #[serde(default = "default_shutdown_timeout")]
    pub shutdown_timeout_secs: u64,

    /// 健康检查间隔(秒)
    #[serde(default = "default_health_check_interval")]
    pub health_check_interval_secs: u64,

    /// PID文件路径
    #[serde(default = "default_pid_file")]
    pub pid_file: String,

    /// 工作目录
    #[serde(default)]
    pub work_dir: Option<String>,
}

/// 日志配置段
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfigFile {
    /// 日志目录
    #[serde(default = "default_log_dir")]
    pub dir: String,

    /// 日志前缀
    #[serde(default = "default_log_prefix")]
    pub prefix: String,

    /// 日志级别
    #[serde(default = "default_log_level")]
    pub level: String,

    /// 日志轮转策略
    #[serde(default)]
    pub rotation: LogRotation,
}

/// 日志轮转策略
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogRotation {
    /// 每日轮转
    Daily,
    /// 按大小轮转(MB)
    Size { max_size_mb: u64 },
    /// 每小时轮转
    Hourly,
    /// 不轮转
    None,
}

impl Default for LogRotation {
    fn default() -> Self {
        Self::Daily
    }
}

/// API服务器配置段
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiConfigFile {
    /// 监听地址
    #[serde(default = "default_api_host")]
    pub host: String,

    /// 监听端口
    #[serde(default = "default_api_port")]
    pub port: u16,

    /// 存储文件路径
    pub store_path: String,
}

// 默认值函数
fn default_shutdown_timeout() -> u64 {
    30
}

fn default_health_check_interval() -> u64 {
    10
}

fn default_pid_file() -> String {
    "/tmp/claudemem-daemon.pid".to_string()
}

fn default_log_dir() -> String {
    "/tmp/claudemem-logs".to_string()
}

fn default_log_prefix() -> String {
    "claudemem".to_string()
}

fn default_log_level() -> String {
    "info".to_string()
}

fn default_api_host() -> String {
    "127.0.0.1".to_string()
}

fn default_api_port() -> u16 {
    3777
}

impl Default for DaemonConfigFile {
    fn default() -> Self {
        Self {
            shutdown_timeout_secs: default_shutdown_timeout(),
            health_check_interval_secs: default_health_check_interval(),
            pid_file: default_pid_file(),
            work_dir: None,
        }
    }
}

impl Default for LoggingConfigFile {
    fn default() -> Self {
        Self {
            dir: default_log_dir(),
            prefix: default_log_prefix(),
            level: default_log_level(),
            rotation: LogRotation::default(),
        }
    }
}

impl Default for ConfigFile {
    fn default() -> Self {
        Self {
            daemon: DaemonConfigFile::default(),
            logging: LoggingConfigFile::default(),
            api: None,
        }
    }
}

/// 配置文件加载器
pub struct ConfigLoader;

impl ConfigLoader {
    /// 查找配置文件
    ///
    /// 按优先级查找:
    /// 1. 当前目录: ./claudemem.yml
    /// 2. 当前目录: ./claudemem.yaml
    /// 3. 当前目录: ./claudemem.toml
    /// 4. 用户配置目录: ~/.config/claudemem/daemon.yml
    /// 5. 系统配置目录: /etc/claudemem/daemon.yml
    pub fn find_config() -> Option<PathBuf> {
        let paths = [
            "./claudemem.yml",
            "./claudemem.yaml",
            "./claudemem.toml",
            "~/.config/claudemem/daemon.yml",
            "~/.config/claudemem/daemon.yaml",
            "~/.config/claudemem/daemon.toml",
            "/etc/claudemem/daemon.yml",
            "/etc/claudemem/daemon.yaml",
            "/etc/claudemem/daemon.toml",
        ];

        for path in paths {
            let expanded = shellexpand::tilde(path);
            let path_buf = PathBuf::from(expanded.as_ref());
            if path_buf.exists() {
                return Some(path_buf);
            }
        }

        None
    }

    /// 从文件加载配置
    pub fn load_from_file(path: &Path) -> DaemonResult<ConfigFile> {
        let content = fs::read_to_string(path).map_err(|e| {
            DaemonError::Config(format!("Failed to read config file {}: {}", path.display(), e))
        })?;

        let ext = path.extension().and_then(|s| s.to_str());

        match ext {
            Some("yml") | Some("yaml") => {
                Self::load_from_yaml(&content).map_err(|e| {
                    DaemonError::Config(format!(
                        "Failed to parse YAML config {}: {}",
                        path.display(),
                        e
                    ))
                })
            }
            Some("toml") => {
                Self::load_from_toml(&content).map_err(|e| {
                    DaemonError::Config(format!(
                        "Failed to parse TOML config {}: {}",
                        path.display(),
                        e
                    ))
                })
            }
            _ => Err(DaemonError::Config(format!(
                "Unsupported config file format: {:?}",
                ext
            ))),
        }
    }

    /// 从YAML加载配置
    fn load_from_yaml(content: &str) -> Result<ConfigFile, serde_yaml::Error> {
        serde_yaml::from_str(content)
    }

    /// 从TOML加载配置
    fn load_from_toml(content: &str) -> Result<ConfigFile, toml::de::Error> {
        toml::from_str(content)
    }

    /// 生成示例配置文件
    pub fn example() -> &'static str {
        r#"# ClaudeMem Daemon 配置文件示例
# 支持YAML和TOML格式

[daemon]
# 优雅关闭超时(秒)
shutdown_timeout_secs = 30

# 健康检查间隔(秒)
health_check_interval_secs = 10

# PID文件路径
pid_file = "/tmp/claudemem-daemon.pid"

# 工作目录(可选)
# work_dir = "/var/lib/claudemem"

[logging]
# 日志目录
dir = "/tmp/claudemem-logs"

# 日志前缀
prefix = "claudemem"

# 日志级别: trace, debug, info, warn, error
level = "info"

# 日志轮转策略: daily, hourly, none, or size
# rotation = "daily"
# rotation.max_size_mb = 100  # 当使用size轮转时

[api]
# API服务器配置(可选)
host = "127.0.0.1"
port = 3777
store_path = "/var/lib/claudemem/store.cmem"
"#
    }

    /// 生成YAML示例
    pub fn example_yaml() -> &'static str {
        r#"# ClaudeMem Daemon 配置文件示例

daemon:
  # 优雅关闭超时(秒)
  shutdown_timeout_secs: 30

  # 健康检查间隔(秒)
  health_check_interval_secs: 10

  # PID文件路径
  pid_file: /tmp/claudemem-daemon.pid

  # 工作目录(可选)
  # work_dir: /var/lib/claudemem

logging:
  # 日志目录
  dir: /tmp/claudemem-logs

  # 日志前缀
  prefix: claudemem

  # 日志级别: trace, debug, info, warn, error
  level: info

  # 日志轮转策略
  rotation: daily  # daily | hourly | none
  # rotation:
  #   size:        # 按大小轮转
  #     max_size_mb: 100

api:
  # API服务器配置(可选)
  host: 127.0.0.1
  port: 3777
  store_path: /var/lib/claudemem/store.cmem
"#
    }
}

impl TryFrom<ConfigFile> for DaemonConfig {
    type Error = DaemonError;

    fn try_from(config: ConfigFile) -> Result<Self, Self::Error> {
        Ok(Self {
            shutdown_timeout_secs: config.daemon.shutdown_timeout_secs,
            health_check_interval_secs: config.daemon.health_check_interval_secs,
            pid_file: config.daemon.pid_file,
            log_dir: config.logging.dir,
            log_prefix: config.logging.prefix,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = ConfigFile::default();
        assert_eq!(config.daemon.shutdown_timeout_secs, 30);
        assert_eq!(config.logging.level, "info");
    }

    #[test]
    fn test_toml_parsing() {
        let toml_content = r#"
            [daemon]
            shutdown_timeout_secs = 60
            pid_file = "/test.pid"

            [logging]
            dir = "/logs"
            prefix = "test"
            level = "debug"
        "#;

        let config: ConfigFile = toml::from_str(toml_content).unwrap();
        assert_eq!(config.daemon.shutdown_timeout_secs, 60);
        assert_eq!(config.logging.level, "debug");
    }

    #[test]
    fn test_yaml_parsing() {
        let yaml_content = r#"
            daemon:
              shutdown_timeout_secs: 60
              pid_file: "/test.pid"

            logging:
              dir: "/logs"
              prefix: "test"
              level: "debug"
        "#;

        let config: ConfigFile = serde_yaml::from_str(yaml_content).unwrap();
        assert_eq!(config.daemon.shutdown_timeout_secs, 60);
        assert_eq!(config.logging.level, "debug");
    }

    #[test]
    fn test_config_to_daemon_config() {
        let file_config = ConfigFile::default();
        let daemon_config = DaemonConfig::try_from(file_config).unwrap();
        assert_eq!(daemon_config.shutdown_timeout_secs, 30);
    }
}
