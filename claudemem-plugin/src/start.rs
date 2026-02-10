//! Start command implementation (SessionStart hook)

use crate::daemon::DaemonClient;
use crate::error::PluginResult;

/// Start command - create a new Claude Code session
pub async fn execute_start(
    session_id: String,
    _session_file: String,
    workspace: String,
) -> PluginResult<StartResponse> {
    let client = DaemonClient::default_port();

    // Check if daemon is running, start if needed
    if !client.health_check().await? {
        return Err(crate::error::PluginError::DaemonNotRunning);
    }

    // Create session via daemon API
    // Note: Parameter name changed from 'workspace' to 'project' to match API contract
    let session = client.create_session(&session_id, &workspace).await?;

    Ok(StartResponse {
        status: "ok".to_string(),
        session_id: session.id,
        created_at: chrono::Utc::now().to_rfc3339(), // Use current time since API doesn't return it
    })
}

/// Start response
#[derive(serde::Serialize)]
pub struct StartResponse {
    pub status: String,
    pub session_id: String,
    pub created_at: String,
}
