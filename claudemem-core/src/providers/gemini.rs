//! Gemini (Google) Provider Implementation

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use super::{AIProvider, ChatRequest, ChatResponse, FinishReason, ProviderConfig, ProviderError, TokenUsage};

/// Gemini Provider
pub struct GeminiProvider {
    config: ProviderConfig,
    client: reqwest::Client,
}

impl GeminiProvider {
    /// Create new Gemini provider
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
        let api_key = std::env::var("GOOGLE_API_KEY")
            .map_err(|_| ProviderError::ConfigError("GOOGLE_API_KEY not set".to_string()))?;

        Self::new(ProviderConfig {
            api_key,
            base_url: Some("https://generativelanguage.googleapis.com/v1beta".to_string()),
            default_model: "gemini-pro".to_string(),
            timeout_seconds: 120,
            max_retries: 3,
            settings: std::collections::HashMap::new(),
        })
    }

    fn get_base_url(&self) -> &str {
        self.config.base_url.as_deref().unwrap_or("https://generativelanguage.googleapis.com/v1beta")
    }
}

/// Gemini API request format
#[derive(Debug, Serialize)]
struct GeminiRequest {
    contents: Vec<GeminiContent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    generation_config: Option<GeminiConfig>,
}

#[derive(Debug, Serialize)]
struct GeminiContent {
    parts: Vec<GeminiPart>,
    role: String,
}

#[derive(Debug, Serialize)]
struct GeminiPart {
    text: String,
}

#[derive(Debug, Serialize)]
struct GeminiConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_output_tokens: Option<u64>,
}

/// Gemini API response format
#[derive(Debug, Deserialize)]
struct GeminiResponse {
    candidates: Vec<GeminiCandidate>,
    usage_metadata: Option<GeminiUsage>,
}

#[derive(Debug, Deserialize)]
struct GeminiCandidate {
    content: GeminiResponseContent,
    finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GeminiResponseContent {
    parts: Vec<GeminiPartResponse>,
}

#[derive(Debug, Deserialize)]
struct GeminiPartResponse {
    text: String,
}

#[derive(Debug, Deserialize)]
struct GeminiUsage {
    prompt_token_count: u64,
    candidates_token_count: u64,
    total_token_count: u64,
}

use std::collections::HashMap;

#[async_trait]
impl AIProvider for GeminiProvider {
    fn name(&self) -> &str {
        "gemini"
    }

    async fn chat(&self, request: ChatRequest) -> Result<ChatResponse, ProviderError> {
        // Convert messages to Gemini format
        let contents: Vec<GeminiContent> = request.messages.iter()
            .filter(|m| m.role != super::MessageRole::System)
            .map(|m| {
                let role = match m.role {
                    super::MessageRole::User => "user",
                    super::MessageRole::Assistant => "model",
                    _ => "user",
                };
                GeminiContent {
                    parts: vec![GeminiPart { text: m.content.clone() }],
                    role: role.to_string(),
                }
            })
            .collect();

        let generation_config = GeminiConfig {
            temperature: request.temperature,
            max_output_tokens: request.max_tokens,
        };

        let gemini_request = GeminiRequest {
            contents,
            generation_config: Some(generation_config),
        };

        let model = request.model.clone().unwrap_or_else(|| self.config.default_model.clone());
        let url = format!(
            "{}/models/{}:generateContent?key={}",
            self.get_base_url(),
            model,
            self.config.api_key
        );

        let response = self.client
            .post(&url)
            .header("content-type", "application/json")
            .json(&gemini_request)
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

        let gemini_response: GeminiResponse = response
            .json()
            .await
            .map_err(|e| ProviderError::InvalidResponse(e.to_string()))?;

        let candidate = gemini_response.candidates.first()
            .ok_or_else(|| ProviderError::InvalidResponse("No candidates in response".to_string()))?;

        let content = candidate.content.parts.first()
            .map(|p| p.text.clone())
            .unwrap_or_default();

        let finish_reason = match candidate.finish_reason.as_deref() {
            Some("STOP") => FinishReason::Stop,
            Some("MAX_TOKENS") => FinishReason::Length,
            Some("SAFETY") => FinishReason::ContentFilter,
            _ => FinishReason::Other,
        };

        let usage = gemini_response.usage_metadata
            .map(|u| TokenUsage::new(u.prompt_token_count, u.candidates_token_count))
            .unwrap_or_else(|| TokenUsage::new(0, 0));

        Ok(ChatResponse {
            content,
            model,
            provider: "gemini".to_string(),
            usage,
            finish_reason,
            metadata: HashMap::new(),
        })
    }

    fn is_available(&self) -> bool {
        !self.config.api_key.is_empty()
    }

    fn supported_models(&self) -> Vec<String> {
        vec![
            "gemini-pro".to_string(),
            "gemini-pro-vision".to_string(),
            "gemini-1.5-pro".to_string(),
            "gemini-1.5-flash".to_string(),
        ]
    }

    fn default_model(&self) -> &str {
        &self.config.default_model
    }

    fn estimate_cost(&self, request: &ChatRequest) -> Option<f64> {
        // Rough token estimation (4 chars per token)
        let total_chars: usize = request.messages.iter().map(|m| m.content.len()).sum();
        let estimated_tokens = (total_chars / 4) as u64;

        // Gemini Pro pricing: $0.0005/1K input, $0.0015/1K output
        let input_cost = (estimated_tokens as f64 / 1000.0) * 0.0005;
        let output_cost = (estimated_tokens as f64 / 1000.0) * 0.0015 * 2.0;

        Some(input_cost + output_cost)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gemini_provider_creation() {
        let config = ProviderConfig {
            api_key: "test-key".to_string(),
            base_url: None,
            default_model: "gemini-pro".to_string(),
            timeout_seconds: 60,
            max_retries: 3,
            settings: HashMap::new(),
        };

        let provider = GeminiProvider::new(config);
        assert!(provider.is_ok());
    }

    #[test]
    fn test_gemini_supported_models() {
        let config = ProviderConfig {
            api_key: "test-key".to_string(),
            base_url: None,
            default_model: "gemini-pro".to_string(),
            timeout_seconds: 60,
            max_retries: 3,
            settings: HashMap::new(),
        };

        let provider = GeminiProvider::new(config).unwrap();
        let models = provider.supported_models();

        assert!(models.contains(&"gemini-pro".to_string()));
        assert!(models.contains(&"gemini-1.5-pro".to_string()));
    }

    #[test]
    fn test_gemini_cost_estimation() {
        let config = ProviderConfig {
            api_key: "test-key".to_string(),
            base_url: None,
            default_model: "gemini-pro".to_string(),
            timeout_seconds: 60,
            max_retries: 3,
            settings: HashMap::new(),
        };

        let provider = GeminiProvider::new(config).unwrap();
        let request = ChatRequest::new()
            .user("Test message for cost estimation.");

        let cost = provider.estimate_cost(&request);
        assert!(cost.is_some());
        // Gemini is cheaper than Claude
        assert!(cost.unwrap() < 0.001);
    }
}
