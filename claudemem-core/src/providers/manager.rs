//! Provider Manager for multi-provider support
//!
//! Manages multiple AI providers and enables switching between them

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

use super::{AIProvider, ChatRequest, ChatResponse, ProviderConfig, ProviderError, ProviderType};
use super::{ClaudeProvider, GeminiProvider, OpenRouterProvider};

/// Provider manager for multi-provider support
pub struct ProviderManager {
    providers: Arc<RwLock<HashMap<ProviderType, Box<dyn AIProvider>>>>,
    default_provider: Arc<RwLock<Option<ProviderType>>>,
}

impl ProviderManager {
    /// Create new provider manager
    pub fn new() -> Self {
        Self {
            providers: Arc::new(RwLock::new(HashMap::new())),
            default_provider: Arc::new(RwLock::new(None)),
        }
    }

    /// Register a provider
    pub async fn register_provider(&self, provider_type: ProviderType, provider: Box<dyn AIProvider>) {
        let mut providers = self.providers.write().await;
        providers.insert(provider_type.clone(), provider);

        // Set as default if first provider
        let mut default = self.default_provider.write().await;
        if default.is_none() {
            *default = Some(provider_type);
        }
    }

    /// Register Claude provider
    pub async fn register_claude(&self, config: ProviderConfig) -> Result<(), ProviderError> {
        let provider = ClaudeProvider::new(config)?;
        self.register_provider(ProviderType::Claude, Box::new(provider)).await;
        Ok(())
    }

    /// Register Gemini provider
    pub async fn register_gemini(&self, config: ProviderConfig) -> Result<(), ProviderError> {
        let provider = GeminiProvider::new(config)?;
        self.register_provider(ProviderType::Gemini, Box::new(provider)).await;
        Ok(())
    }

    /// Register OpenRouter provider
    pub async fn register_openrouter(&self, config: ProviderConfig) -> Result<(), ProviderError> {
        let provider = OpenRouterProvider::new(config)?;
        self.register_provider(ProviderType::OpenRouter, Box::new(provider)).await;
        Ok(())
    }

    /// Set default provider
    pub async fn set_default(&self, provider_type: ProviderType) -> Result<(), ProviderError> {
        let providers = self.providers.read().await;
        if providers.contains_key(&provider_type) {
            let mut default = self.default_provider.write().await;
            *default = Some(provider_type);
            Ok(())
        } else {
            Err(ProviderError::ConfigError(format!("Provider {:?} not registered", provider_type)))
        }
    }

    /// Get default provider
    pub async fn get_default(&self) -> Option<ProviderType> {
        self.default_provider.read().await.clone()
    }

    /// Send chat request using default provider
    pub async fn chat(&self, request: ChatRequest) -> Result<ChatResponse, ProviderError> {
        let default = self.default_provider.read().await;
        let provider_type = default.as_ref()
            .ok_or_else(|| ProviderError::Unavailable("No default provider set".to_string()))?;

        self.chat_with(provider_type.clone(), request).await
    }

    /// Send chat request using specific provider
    pub async fn chat_with(
        &self,
        provider_type: ProviderType,
        request: ChatRequest,
    ) -> Result<ChatResponse, ProviderError> {
        let providers = self.providers.read().await;
        let provider = providers.get(&provider_type)
            .ok_or_else(|| ProviderError::Unavailable(format!("Provider {:?} not registered", provider_type)))?;

        provider.chat(request).await
    }

    /// Check if provider is available
    pub async fn is_available(&self, provider_type: &ProviderType) -> bool {
        let providers = self.providers.read().await;
        providers.get(provider_type).map(|p| p.is_available()).unwrap_or(false)
    }

    /// Get all registered providers
    pub async fn list_providers(&self) -> Vec<ProviderType> {
        let providers = self.providers.read().await;
        providers.keys().cloned().collect()
    }

    /// Get provider info
    pub async fn get_provider_info(&self, provider_type: &ProviderType) -> Option<ProviderInfo> {
        let providers = self.providers.read().await;
        providers.get(provider_type).map(|p| ProviderInfo {
            name: p.name().to_string(),
            available: p.is_available(),
            models: p.supported_models(),
            default_model: p.default_model().to_string(),
        })
    }

    /// Select best available provider
    pub async fn select_best_provider(&self) -> Option<ProviderType> {
        let providers = self.providers.read().await;

        // Priority order: Claude > OpenRouter > Gemini
        let priority = [ProviderType::Claude, ProviderType::OpenRouter, ProviderType::Gemini];

        for provider_type in priority {
            if let Some(provider) = providers.get(&provider_type) {
                if provider.is_available() {
                    return Some(provider_type);
                }
            }
        }

        None
    }

    /// Load providers from environment
    pub async fn from_env() -> Result<Self, ProviderError> {
        let manager = Self::new();

        // Try to load Claude
        if let Ok(provider) = ClaudeProvider::from_env() {
            manager.register_provider(ProviderType::Claude, Box::new(provider)).await;
        }

        // Try to load Gemini
        if let Ok(provider) = GeminiProvider::from_env() {
            manager.register_provider(ProviderType::Gemini, Box::new(provider)).await;
        }

        // Try to load OpenRouter
        if let Ok(provider) = OpenRouterProvider::from_env() {
            manager.register_provider(ProviderType::OpenRouter, Box::new(provider)).await;
        }

        // Set default to best available
        if let Some(best) = manager.select_best_provider().await {
            manager.set_default(best).await?;
        }

        Ok(manager)
    }
}

impl Default for ProviderManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Provider information
#[derive(Debug, Clone)]
pub struct ProviderInfo {
    pub name: String,
    pub available: bool,
    pub models: Vec<String>,
    pub default_model: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_provider_manager_creation() {
        let manager = ProviderManager::new();
        assert!(manager.list_providers().await.is_empty());
    }

    #[tokio::test]
    async fn test_register_provider() {
        let manager = ProviderManager::new();

        let config = ProviderConfig {
            api_key: "test-key".to_string(),
            base_url: None,
            default_model: "claude-3-opus".to_string(),
            timeout_seconds: 60,
            max_retries: 3,
            settings: HashMap::new(),
        };

        let result = manager.register_claude(config).await;
        assert!(result.is_ok());

        let providers = manager.list_providers().await;
        assert_eq!(providers.len(), 1);
        assert!(providers.contains(&ProviderType::Claude));
    }

    #[tokio::test]
    async fn test_set_default() {
        let manager = ProviderManager::new();

        let config = ProviderConfig {
            api_key: "test-key".to_string(),
            base_url: None,
            default_model: "claude-3-opus".to_string(),
            timeout_seconds: 60,
            max_retries: 3,
            settings: HashMap::new(),
        };

        manager.register_claude(config).await.unwrap();
        manager.set_default(ProviderType::Claude).await.unwrap();

        let default = manager.get_default().await;
        assert_eq!(default, Some(ProviderType::Claude));
    }

    #[tokio::test]
    async fn test_is_available() {
        let manager = ProviderManager::new();

        let config = ProviderConfig {
            api_key: "test-key".to_string(),
            base_url: None,
            default_model: "claude-3-opus".to_string(),
            timeout_seconds: 60,
            max_retries: 3,
            settings: HashMap::new(),
        };

        manager.register_claude(config).await.unwrap();

        let available = manager.is_available(&ProviderType::Claude).await;
        assert!(available);
    }

    #[tokio::test]
    async fn test_select_best_provider() {
        let manager = ProviderManager::new();

        // No providers
        let best = manager.select_best_provider().await;
        assert!(best.is_none());

        // Add Gemini (lowest priority)
        let config = ProviderConfig {
            api_key: "test-key".to_string(),
            base_url: None,
            default_model: "gemini-pro".to_string(),
            timeout_seconds: 60,
            max_retries: 3,
            settings: HashMap::new(),
        };
        manager.register_gemini(config).await.unwrap();

        let best = manager.select_best_provider().await;
        assert_eq!(best, Some(ProviderType::Gemini));

        // Add Claude (highest priority)
        let config = ProviderConfig {
            api_key: "test-key".to_string(),
            base_url: None,
            default_model: "claude-3-opus".to_string(),
            timeout_seconds: 60,
            max_retries: 3,
            settings: HashMap::new(),
        };
        manager.register_claude(config).await.unwrap();

        let best = manager.select_best_provider().await;
        assert_eq!(best, Some(ProviderType::Claude));
    }

    #[tokio::test]
    async fn test_get_provider_info() {
        let manager = ProviderManager::new();

        let config = ProviderConfig {
            api_key: "test-key".to_string(),
            base_url: None,
            default_model: "claude-3-opus".to_string(),
            timeout_seconds: 60,
            max_retries: 3,
            settings: HashMap::new(),
        };

        manager.register_claude(config).await.unwrap();

        let info = manager.get_provider_info(&ProviderType::Claude).await;
        assert!(info.is_some());

        let info = info.unwrap();
        assert_eq!(info.name, "claude");
        assert!(info.available);
        assert!(!info.models.is_empty());
    }
}
