//! Observation command implementation (PostToolUse hook)

use crate::daemon::DaemonClient;
use crate::error::{PluginError, PluginResult};

/// Observation command - record a tool use observation
pub async fn execute_observation(
    session_id: String,
    tool: String,
    input: String,
    output: String,
    _timestamp: Option<String>,
) -> PluginResult<ObservationResponse> {
    let client = DaemonClient::default_port();

    // Parse JSON inputs
    let input_value: serde_json::Value = serde_json::from_str(&input).map_err(|e| {
        PluginError::InvalidJson {
            field: "input".to_string(),
            error: e.to_string(),
        }
    })?;

    let output_value: serde_json::Value = serde_json::from_str(&output).map_err(|e| {
        PluginError::InvalidJson {
            field: "output".to_string(),
            error: e.to_string(),
        }
    })?;

    // Create observation via daemon API
    let observation = client
        .create_observation(&session_id, &tool, &input_value, &output_value)
        .await?;

    Ok(ObservationResponse {
        status: "ok".to_string(),
        observation_id: observation.id,
    })
}

/// Observation response
#[derive(serde::Serialize)]
pub struct ObservationResponse {
    pub status: String,
    pub observation_id: String,
}
