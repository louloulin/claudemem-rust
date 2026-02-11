//! Daemon HTTP client for plugin operations

use crate::error::{PluginError, PluginResult};
use reqwest::Client;
use serde::Deserialize;
use std::time::Duration;

/// Default daemon port
const DEFAULT_DAEMON_PORT: u16 = 37778;

/// Daemon HTTP client
pub struct DaemonClient {
    client: Client,
    base_url: String,
}

impl DaemonClient {
    /// Create a new daemon client
    pub fn new(port: u16) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(5))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            client,
            base_url: format!("http://127.0.0.1:{}", port),
        }
    }

    /// Create client with default port
    pub fn default_port() -> Self {
        Self::new(DEFAULT_DAEMON_PORT)
    }

    /// Check if daemon is running
    pub async fn health_check(&self) -> PluginResult<bool> {
        let url = format!("{}/health", self.base_url);
        let response = self.client.get(&url).send().await?;

        Ok(response.status().is_success())
    }

    /// Create a new session
    pub async fn create_session(
        &self,
        session_id: &str,
        project: &str,
    ) -> PluginResult<CreateSessionResponse> {
        let url = format!("{}/api/sessions", self.base_url);

        #[derive(serde::Serialize)]
        struct CreateSessionRequest {
            project: String,
            user_prompt: String,
        }

        let request = CreateSessionRequest {
            project: project.to_string(),
            user_prompt: "Claude Code session started".to_string(), // Default prompt
        };

        let response = self.client.post(&url).json(&request).send().await?;

        if !response.status().is_success() {
            return Err(PluginError::StorageError(format!(
                "Failed to create session: {}",
                response.status()
            )));
        }

        let session: CreateSessionResponse = response.json().await?;
        Ok(session)
    }

    /// Create an observation
    pub async fn create_observation(
        &self,
        session_id: &str,
        tool: &str,
        input: &serde_json::Value,
        output: &serde_json::Value,
    ) -> PluginResult<ObservationResponse> {
        let url = format!("{}/api/observations", self.base_url);

        #[derive(serde::Serialize)]
        struct CreateObservationRequest {
            session_id: String,
            tool_name: String,
            input: serde_json::Value,
            output: serde_json::Value,
        }

        let request = CreateObservationRequest {
            session_id: session_id.to_string(),
            tool_name: tool.to_string(),
            input: input.clone(),
            output: output.clone(),
        };

        let response = self.client.post(&url).json(&request).send().await?;

        if !response.status().is_success() {
            return Err(PluginError::StorageError(format!(
                "Failed to create observation: {}",
                response.status()
            )));
        }

        let observation: ObservationResponse = response.json().await?;
        Ok(observation)
    }

    /// Create a summary
    pub async fn create_summary(&self, session_id: &str) -> PluginResult<SummaryResponse> {
        let url = format!("{}/api/summaries", self.base_url);

        #[derive(serde::Serialize)]
        struct CreateSummaryRequest {
            session_id: String,
        }

        let request = CreateSummaryRequest {
            session_id: session_id.to_string(),
        };

        let response = self.client.post(&url).json(&request).send().await?;

        if !response.status().is_success() {
            return Err(PluginError::StorageError(format!(
                "Failed to create summary: {}",
                response.status()
            )));
        }

        let summary: SummaryResponse = response.json().await?;
        Ok(summary)
    }
}

/// Session creation response
#[derive(Debug, Deserialize)]
pub struct CreateSessionResponse {
    pub id: String,
}

/// Observation creation response
#[derive(Debug, Deserialize)]
pub struct ObservationResponse {
    pub id: String,
}

/// Summary creation response
#[derive(Debug, Deserialize)]
pub struct SummaryResponse {
    pub id: String,
    pub observations_count: Option<usize>,
}

/// Get session response
#[derive(Debug, Deserialize)]
pub struct GetSessionResponse {
    pub id: String,
    pub project: String,
    pub status: String,
}

/// Get observations response
#[derive(Debug, Deserialize)]
pub struct GetObservationsResponse {
    pub observations: Vec<serde_json::Value>,
}

/// Get latest summary response
#[derive(Debug, Deserialize)]
pub struct GetLatestSummaryResponse {
    pub summary: Option<serde_json::Value>,
}

/// Search response
#[derive(Debug, Deserialize)]
pub struct SearchResponse {
    pub results: Vec<SearchResult>,
}

#[derive(Debug, Deserialize)]
pub struct SearchResult {
    pub id: String,
    pub content: String,
    pub session_id: String,
    #[serde(rename = "observation_type")]
    pub observation_type: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
}
