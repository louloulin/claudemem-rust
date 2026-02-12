//! OpenRouter Provider Implementation
//!
//! OpenRouter provides access to multiple AI models through a unified API

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use super::{AIProvider, ChatRequest, ChatResponse, FinishReason, ProviderConfig, ProviderError, TokenUsage};

/// OpenRouter Provider
pub struct OpenRouterProvider {
    config: ProviderConfig,
    client: reqwest::Client,
}

impl OpenRouterProvider {
    /// Create new OpenRouter provider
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
        let api_key = std::env::var("OPENROUTER_API_KEY")
            .map_err(|_| ProviderError::ConfigError("OPENROUTER_API_KEY not set".to_string()))?;

        Self::new(ProviderConfig {
            api_key,
            base_url: Some("https://openrouter.ai/api/v1".to_string()),
            default_model: "anthropic/claude-3-opus".to_string(),
            timeout_seconds: 120,
            max_retries: 3,
            settings: std::collections::HashMap::new(),
        })
    }

    fn get_base_url(&self) -> &str {
        self.config.base_url.as_deref().unwrap_or("https://openrouter.ai/api/v1")
    }
}

/// OpenRouter API request format (OpenAI-compatible)
#[derive(Debug, Serialize)]
struct OpenRouterRequest {
    model: String,
    messages: Vec<OpenRouterMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u64>,
}

#[derive(Debug, Serialize)]
struct OpenRouterMessage {
    role: String,
    content: String,
}

/// OpenRouter API response format (OpenAI-compatible)
#[derive(Debug, Deserialize)]
struct OpenRouterResponse {
    choices: Vec<OpenRouterChoice>,
    model: String,
    usage: OpenRouterUsage,
}

#[derive(Debug, Deserialize)]
struct OpenRouterChoice {
    message: OpenRouterMessageResponse,
    finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OpenRouterMessageResponse {
    content: String,
}

#[derive(Debug, Deserialize)]
struct OpenRouterUsage {
    prompt_tokens: u64,
    completion_tokens: u64,
    total_tokens: u64,
}

use std::collections::HashMap;

#[async_trait]
impl AIProvider for OpenRouterProvider {
    fn name(&self) -> &str {
        "openrouter"
    }

    async fn chat(&self, request: ChatRequest) -> Result<ChatResponse, ProviderError> {
        let messages: Vec<OpenRouterMessage> = request.messages.iter()
            .map(|m| {
                let role = match m.role {
                    super::MessageRole::System => "system",
                    super::MessageRole::User => "user",
                    super::MessageRole::Assistant => "assistant",
                };
                OpenRouterMessage {
                    role: role.to_string(),
                    content: m.content.clone(),
                }
            })
            .collect();

        let openrouter_request = OpenRouterRequest {
            model: request.model.clone().unwrap_or_else(|| self.config.default_model.clone()),
            messages,
            temperature: request.temperature,
            max_tokens: request.max_tokens,
        };

        let url = format!("{}/chat/completions", self.get_base_url());

        let response = self.client
            .post(&url)
            .header("authorization", format!("Bearer {}", self.config.api_key))
            .header("content-type", "application/json")
            .header("http-referer", "https://github.com/claudemem")
            .json(&openrouter_request)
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

        let openrouter_response: OpenRouterResponse = response
            .json()
            .await
            .map_err(|e| ProviderError::InvalidResponse(e.to_string()))?;

        let choice = openrouter_response.choices.first()
            .ok_or_else(|| ProviderError::InvalidResponse("No choices in response".to_string()))?;

        let finish_reason = match choice.finish_reason.as_deref() {
            Some("stop") => FinishReason::Stop,
            Some("length") => FinishReason::Length,
            Some("content_filter") => FinishReason::ContentFilter,
            _ => FinishReason::Other,
        };

        Ok(ChatResponse {
            content: choice.message.content.clone(),
            model: openrouter_response.model,
            provider: "openrouter".to_string(),
            usage: TokenUsage::new(
                openrouter_response.usage.prompt_tokens,
                openrouter_response.usage.completion_tokens,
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
            // Anthropic
            "anthropic/claude-3-opus".to_string(),
            "anthropic/claude-3-sonnet".to_string(),
            "anthropic/claude-3-haiku".to_string(),
            // OpenAI
            "openai/gpt-4-turbo".to_string(),
            "openai/gpt-4o".to_string(),
            "openai/gpt-3.5-turbo".to_string(),
            // Google
            "google/gemini-pro".to_string(),
            "google/gemini-pro-vision".to_string(),
            // Meta
            "meta-llama/llama-3-70b-instruct".to_string(),
            // Mistral
            "mistralai/mixtral-8x7b-instruct".to_string(),
        ]
    }

    fn default_model(&self) -> &str {
        &self.config.default_model
    }

    fn estimate_cost(&self, request: &ChatRequest) -> Option<f64> {
        // Rough token estimation
        let total_chars: usize = request.messages.iter().map(|m| m.content.len()).sum();
        let estimated_tokens = (total_chars / 4) as u64;

        // OpenRouter pricing varies by model, use average
        let input_cost = (estimated_tokens as f64 / 1000.0) * 0.01;
        let output_cost = (estimated_tokens as f64 / 1000.0) * 0.03;

        Some(input_cost + output_cost)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_openrouter_provider_creation() {
        let config = ProviderConfig {
            api_key: "test-key".to_string(),
            base_url: None,
            default_model: "anthropic/claude-3-opus".to_string(),
            timeout_seconds: 60,
            max_retries: 3,
            settings: HashMap::new(),
        };

        let provider = OpenRouterProvider::new(config);
        assert!(provider.is_ok());
    }

    #[test]
    fn test_openrouter_supported_models() {
        let config = ProviderConfig {
            api_key: "test-key".to_string(),
            base_url: None,
            default_model: "anthropic/claude-3-opus".to_string(),
            timeout_seconds: 60,
            max_retries: 3,
            settings: HashMap::new(),
        };

        let provider = OpenRouterProvider::new(config).unwrap();
        let models = provider.supported_models();

        assert!(models.contains(&"anthropic/claude-3-opus".to_string()));
        assert!(models.contains(&"openai/gpt-4-turbo".to_string()));
        assert!(models.contains(&"google/gemini-pro".to_string()));
    }
}
