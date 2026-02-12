//! Claude (Anthropic) Provider Implementation

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use super::{AIProvider, ChatRequest, ChatResponse, FinishReason, ProviderConfig, ProviderError, TokenUsage};

/// Claude Provider
pub struct ClaudeProvider {
    config: ProviderConfig,
    client: reqwest::Client,
}

impl ClaudeProvider {
    /// Create new Claude provider
    pub fn new(config: ProviderConfig) -> Result<Self, ProviderError> {
        if config.api_key.is_empty() {
            return Err(ProviderError::ConfigError("API key is required".to_string()));
        }

        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(config.timeout_seconds))
            .build()
            .map_err(|e| ProviderError::ConfigError(e.to_string()))?;

        Ok(Self { config, client })
    }

    /// Create from environment
    pub fn from_env() -> Result<Self, ProviderError> {
        let api_key = std::env::var("ANTHROPIC_API_KEY")
            .map_err(|_| ProviderError::ConfigError("ANTHROPIC_API_KEY not set".to_string()))?;

        Self::new(ProviderConfig {
            api_key,
            base_url: Some("https://api.anthropic.com/v1".to_string()),
            default_model: "claude-3-opus-20240229".to_string(),
            timeout_seconds: 120,
            max_retries: 3,
            settings: HashMap::new(),
        })
    }

    fn get_base_url(&self) -> &str {
        self.config.base_url.as_deref().unwrap_or("https://api.anthropic.com/v1")
    }
}

/// Claude API request format
#[derive(Debug, Serialize)]
struct ClaudeRequest {
    model: String,
    messages: Vec<ClaudeMessage>,
    max_tokens: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    system: Option<String>,
}

#[derive(Debug, Serialize)]
struct ClaudeMessage {
    role: String,
    content: String,
}

/// Claude API response format
#[derive(Debug, Deserialize)]
struct ClaudeResponse {
    content: Vec<ClaudeContent>,
    model: String,
    usage: ClaudeUsage,
    stop_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ClaudeContent {
    text: String,
}

#[derive(Debug, Deserialize)]
struct ClaudeUsage {
    input_tokens: u64,
    output_tokens: u64,
}

use std::collections::HashMap;

#[async_trait]
impl AIProvider for ClaudeProvider {
    fn name(&self) -> &str {
        "claude"
    }

    async fn chat(&self, request: ChatRequest) -> Result<ChatResponse, ProviderError> {
        // Extract system message
        let system = request.messages.iter()
            .find(|m| m.role == super::MessageRole::System)
            .map(|m| m.content.clone());

        // Convert messages
        let messages: Vec<ClaudeMessage> = request.messages.iter()
            .filter(|m| m.role != super::MessageRole::System)
            .map(|m| ClaudeMessage {
                role: match m.role {
                    super::MessageRole::User => "user".to_string(),
                    super::MessageRole::Assistant => "assistant".to_string(),
                    _ => "user".to_string(),
                },
                content: m.content.clone(),
            })
            .collect();

        let claude_request = ClaudeRequest {
            model: request.model.clone().unwrap_or_else(|| self.config.default_model.clone()),
            messages,
            max_tokens: request.max_tokens.unwrap_or(4096),
            temperature: request.temperature,
            system,
        };

        let url = format!("{}/messages", self.get_base_url());

        let response = self.client
            .post(&url)
            .header("x-api-key", &self.config.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("content-type", "application/json")
            .json(&claude_request)
            .send()
            .await
            .map_err(|e| {
                if e.is_timeout() {
                    ProviderError::Timeout
                } else {
                    ProviderError::NetworkError(e.to_string())
                }
            })?;

        let status = response.status();
        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(ProviderError::ApiError(format!("HTTP {}: {}", status, error_text)));
        }

        let claude_response: ClaudeResponse = response
            .json()
            .await
            .map_err(|e| ProviderError::InvalidResponse(e.to_string()))?;

        // Extract content
        let content = claude_response.content
            .first()
            .map(|c| c.text.clone())
            .unwrap_or_default();

        // Determine finish reason
        let finish_reason = match claude_response.stop_reason.as_deref() {
            Some("end_turn") | Some("stop") => FinishReason::Stop,
            Some("max_tokens") => FinishReason::Length,
            Some("content_filter") => FinishReason::ContentFilter,
            _ => FinishReason::Other,
        };

        Ok(ChatResponse {
            content,
            model: claude_response.model,
            provider: "claude".to_string(),
            usage: TokenUsage::new(
                claude_response.usage.input_tokens,
                claude_response.usage.output_tokens,
            ),
            finish_reason,
            metadata: HashMap::new(),
        })
    }

    fn is_available(&self) -> bool {
        !self.config.api_key.is_empty()
    }

    fn supported_models(&self) -> Vec<String> {
        vec![
            "claude-3-opus-20240229".to_string(),
            "claude-3-sonnet-20240229".to_string(),
            "claude-3-haiku-20240307".to_string(),
            "claude-3-5-sonnet-20241022".to_string(),
        ]
    }

    fn default_model(&self) -> &str {
        &self.config.default_model
    }

    fn estimate_cost(&self, request: &ChatRequest) -> Option<f64> {
        // Rough token estimation (4 chars per token)
        let total_chars: usize = request.messages.iter().map(|m| m.content.len()).sum();
        let estimated_tokens = (total_chars / 4) as u64;

        // Claude-3 Opus pricing: $0.015/1K input, $0.075/1K output
        let input_cost = (estimated_tokens as f64 / 1000.0) * 0.015;
        let output_cost = (estimated_tokens as f64 / 1000.0) * 0.075 * 2.0; // Assume 2x output

        Some(input_cost + output_cost)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_claude_provider_creation() {
        let config = ProviderConfig {
            api_key: "test-key".to_string(),
            base_url: None,
            default_model: "claude-3-opus".to_string(),
            timeout_seconds: 60,
            max_retries: 3,
            settings: HashMap::new(),
        };

        let provider = ClaudeProvider::new(config);
        assert!(provider.is_ok());
    }

    #[test]
    fn test_claude_provider_requires_api_key() {
        let config = ProviderConfig {
            api_key: "".to_string(),
            base_url: None,
            default_model: "claude-3-opus".to_string(),
            timeout_seconds: 60,
            max_retries: 3,
            settings: HashMap::new(),
        };

        let provider = ClaudeProvider::new(config);
        assert!(provider.is_err());
    }

    #[test]
    fn test_supported_models() {
        let config = ProviderConfig {
            api_key: "test-key".to_string(),
            base_url: None,
            default_model: "claude-3-opus".to_string(),
            timeout_seconds: 60,
            max_retries: 3,
            settings: HashMap::new(),
        };

        let provider = ClaudeProvider::new(config).unwrap();
        let models = provider.supported_models();

        assert!(models.contains(&"claude-3-opus-20240229".to_string()));
        assert!(models.contains(&"claude-3-sonnet-20240229".to_string()));
    }

    #[test]
    fn test_cost_estimation() {
        let config = ProviderConfig {
            api_key: "test-key".to_string(),
            base_url: None,
            default_model: "claude-3-opus".to_string(),
            timeout_seconds: 60,
            max_retries: 3,
            settings: HashMap::new(),
        };

        let provider = ClaudeProvider::new(config).unwrap();
        let request = ChatRequest::new()
            .user("Hello, this is a test message that should be long enough to estimate tokens.");

        let cost = provider.estimate_cost(&request);
        assert!(cost.is_some());
        assert!(cost.unwrap() > 0.0);
    }
}
