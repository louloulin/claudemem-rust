//! Setup command implementation

use crate::daemon::DaemonClient;
use crate::error::PluginResult;
use std::path::PathBuf;

/// Setup command - initialize plugin configuration
pub async fn execute_setup() -> PluginResult<SetupResponse> {
    // Check if daemon is running
    let client = DaemonClient::default_port();
    let is_running = client.health_check().await.ok();

    let config_path = default_config_path();

    // Create config directory if it doesn't exist
    if let Some(parent) = config_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    // Create default config if it doesn't exist
    if !config_path.exists() {
        let default_config = r#"[store]
path = "~/.claude-mem/store.cmem"

[daemon]
port = 37778
pid_file = "/tmp/claudemem-daemon.pid"

[logging]
level = "info"
"#;
        std::fs::write(&config_path, default_config)?;
    }

    Ok(SetupResponse {
        status: "ok".to_string(),
        message: "Plugin initialized".to_string(),
        config_path: config_path.to_string_lossy().to_string(),
        daemon_running: is_running,
    })
}

/// Get default configuration path
fn default_config_path() -> PathBuf {
    dirs::home_dir()
        .map(|home| home.join(".claude-mem").join("config.toml"))
        .unwrap_or_else(|| PathBuf::from("~/.claude-mem/config.toml"))
}

/// Setup response
#[derive(serde::Serialize)]
pub struct SetupResponse {
    pub status: String,
    pub message: String,
    pub config_path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub daemon_running: Option<bool>,
}
