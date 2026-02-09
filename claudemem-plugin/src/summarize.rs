//! Summarize command implementation (Stop hook)

use crate::daemon::DaemonClient;
use crate::error::PluginResult;

/// Summarize command - generate session summary
pub async fn execute_summarize(session_id: String) -> PluginResult<SummarizeResponse> {
    let client = DaemonClient::default_port();

    // Create summary via daemon API
    let summary = client.create_summary(&session_id).await?;

    Ok(SummarizeResponse {
        status: "ok".to_string(),
        summary_id: summary.id,
        observations_count: summary.observations_count,
    })
}

/// Summarize response
#[derive(serde::Serialize)]
pub struct SummarizeResponse {
    pub status: String,
    pub summary_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub observations_count: Option<usize>,
}
