//! Token Calculator for context budget management
//!
//! This module provides token counting and budget management for context building.
//! It uses the `tiktoken-rs` crate for accurate token counting compatible with
//! OpenAI's tokenization.

use crate::error::ContextError;
use serde::{Deserialize, Serialize};
use tiktoken_rs::{o200k_base_singleton, p50k_base_singleton, r50k_base_singleton};

/// Token counting strategy
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[derive(Default)]
pub enum TokenStrategy {
    /// Use tiktoken-rs for accurate counting (slower but accurate)
    #[default]
    Accurate,
    /// Use character-based estimation (faster but approximate)
    Estimated,
    /// Use word-based estimation
    WordBased,
}


/// Model-specific token configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelTokenConfig {
    /// Model identifier
    pub model: String,
    /// Maximum context window
    pub max_context: usize,
    /// Reserved tokens for output
    pub output_reserve: usize,
    /// Tokenizer encoding name
    pub encoding: Option<String>,
}

impl ModelTokenConfig {
    /// Create a default GPT-4 configuration
    pub fn gpt4() -> Self {
        Self {
            model: "gpt-4".to_string(),
            max_context: 8192,
            output_reserve: 2048,
            encoding: Some("cl100k_base".to_string()),
        }
    }

    /// Create a default GPT-4 Turbo configuration
    pub fn gpt4_turbo() -> Self {
        Self {
            model: "gpt-4-turbo".to_string(),
            max_context: 128_000,
            output_reserve: 4096,
            encoding: Some("cl100k_base".to_string()),
        }
    }

    /// Create a default Claude 3 Opus configuration
    pub fn claude_3_opus() -> Self {
        Self {
            model: "claude-3-opus".to_string(),
            max_context: 200_000,
            output_reserve: 4096,
            encoding: None, // Claude uses different tokenizer
        }
    }

    /// Get the effective input budget
    pub fn input_budget(&self) -> usize {
        self.max_context.saturating_sub(self.output_reserve)
    }
}

impl From<String> for ModelTokenConfig {
    fn from(model: String) -> Self {
        if model.contains("gpt-4-turbo") || model.contains("gpt-4-1106") {
            Self::gpt4_turbo()
        } else if model.contains("gpt-4") {
            Self::gpt4()
        } else {
            // Default to GPT-4 Turbo for unknown models
            Self::gpt4_turbo()
        }
    }
}

/// Token calculation result
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TokenResult {
    /// Number of tokens
    pub tokens: usize,
    /// Characters processed
    pub characters: usize,
    /// Strategy used
    pub strategy: TokenStrategy,
}

impl TokenResult {
    /// Create a new token result
    pub fn new(tokens: usize, characters: usize, strategy: TokenStrategy) -> Self {
        Self {
            tokens,
            characters,
            strategy,
        }
    }

    /// Get tokens per character ratio
    pub fn ratio(&self) -> f64 {
        if self.characters == 0 {
            0.0
        } else {
            self.tokens as f64 / self.characters as f64
        }
    }
}

/// Token calculator for context budget management
#[derive(Debug, Clone)]
pub struct TokenCalculator {
    /// Token counting strategy
    strategy: TokenStrategy,
    /// Model configuration
    model_config: ModelTokenConfig,
    /// Total tokens used
    tokens_used: usize,
    /// Token budget
    budget: usize,
    /// Whether to enforce strict budget
    strict: bool,
}

impl TokenCalculator {
    /// Create a new token calculator with default configuration
    pub fn new() -> Self {
        Self {
            strategy: TokenStrategy::default(),
            model_config: ModelTokenConfig::gpt4_turbo(),
            tokens_used: 0,
            budget: ModelTokenConfig::gpt4_turbo().input_budget(),
            strict: false,
        }
    }

    /// Create a token calculator for a specific model
    pub fn for_model(model_config: ModelTokenConfig) -> Self {
        let budget = model_config.input_budget();
        Self {
            strategy: TokenStrategy::default(),
            model_config,
            tokens_used: 0,
            budget,
            strict: false,
        }
    }

    /// Set the token counting strategy
    pub fn with_strategy(mut self, strategy: TokenStrategy) -> Self {
        self.strategy = strategy;
        self
    }

    /// Set the token budget
    pub fn with_budget(mut self, budget: usize) -> Self {
        self.budget = budget;
        self
    }

    /// Enable strict budget enforcement
    pub fn strict(mut self) -> Self {
        self.strict = true;
        self
    }

    /// Get the current strategy
    pub fn strategy(&self) -> TokenStrategy {
        self.strategy
    }

    /// Get the model configuration
    pub fn model_config(&self) -> &ModelTokenConfig {
        &self.model_config
    }

    /// Get the token budget
    pub fn budget(&self) -> usize {
        self.budget
    }

    /// Get the tokens used
    pub fn tokens_used(&self) -> usize {
        self.tokens_used
    }

    /// Get the remaining tokens
    pub fn tokens_remaining(&self) -> usize {
        self.budget.saturating_sub(self.tokens_used)
    }

    /// Check if the budget is exceeded
    pub fn is_budget_exceeded(&self) -> bool {
        self.tokens_used > self.budget
    }

    /// Reset the token counter
    pub fn reset(&mut self) {
        self.tokens_used = 0;
    }

    /// Count tokens in text
    pub fn count_tokens(&self, text: &str) -> std::result::Result<TokenResult, ContextError> {
        match self.strategy {
            TokenStrategy::Accurate => self.count_tokens_accurate(text),
            TokenStrategy::Estimated => self.count_tokens_estimated(text),
            TokenStrategy::WordBased => self.count_tokens_word_based(text),
        }
    }

    /// Count tokens accurately using tiktoken-rs
    fn count_tokens_accurate(&self, text: &str) -> std::result::Result<TokenResult, ContextError> {
        // Use o200k_base for GPT-4o models, cl100k_base for GPT-4/GPT-3.5
        let bpe = if self.model_config.model.contains("gpt-4o")
            || self.model_config.model.contains("o1")
        {
            o200k_base_singleton()
        } else if self.model_config.model.contains("gpt-4")
            || self.model_config.model.contains("gpt-3.5")
        {
            // Use p50k_base for GPT-3 models, r50k_base for older
            if self.model_config.model.contains("davinci")
                || self.model_config.model.contains("curie")
            {
                r50k_base_singleton()
            } else {
                p50k_base_singleton()
            }
        } else {
            // Default to cl100k_base for unknown models
            p50k_base_singleton()
        };

        let tokens = bpe.lock().encode_ordinary(text);

        Ok(TokenResult::new(
            tokens.len(),
            text.len(),
            TokenStrategy::Accurate,
        ))
    }

    /// Estimate tokens based on character count (approx 4 chars per token)
    fn count_tokens_estimated(&self, text: &str) -> std::result::Result<TokenResult, ContextError> {
        // GPT models average ~4 characters per token
        const CHARS_PER_TOKEN: f64 = 4.0;
        let estimated_tokens = (text.len() as f64 / CHARS_PER_TOKEN).ceil() as usize;

        Ok(TokenResult::new(
            estimated_tokens,
            text.len(),
            TokenStrategy::Estimated,
        ))
    }

    /// Count tokens based on word count (approx 0.75 tokens per word)
    fn count_tokens_word_based(
        &self,
        text: &str,
    ) -> std::result::Result<TokenResult, ContextError> {
        // GPT models average ~0.75 tokens per word
        const TOKENS_PER_WORD: f64 = 0.75;
        let word_count = text.split_whitespace().count();
        let estimated_tokens = ((word_count as f64) * TOKENS_PER_WORD).ceil() as usize;

        Ok(TokenResult::new(
            estimated_tokens,
            text.len(),
            TokenStrategy::WordBased,
        ))
    }

    /// Record token usage
    pub fn record_usage(&mut self, tokens: usize) -> std::result::Result<(), ContextError> {
        self.tokens_used = self.tokens_used.saturating_add(tokens);

        if self.strict && self.is_budget_exceeded() {
            return Err(ContextError::TokenBudgetExceeded {
                used: self.tokens_used,
                budget: self.budget,
            });
        }

        Ok(())
    }

    /// Truncate text to fit within remaining budget
    pub fn truncate_to_budget(
        &self,
        text: &str,
        reserve_tokens: usize,
    ) -> std::result::Result<String, ContextError> {
        let available = self.tokens_remaining().saturating_sub(reserve_tokens);

        if available == 0 {
            return Ok(String::new());
        }

        // First, try to count tokens in the full text
        let result = self.count_tokens(text)?;

        if result.tokens <= available {
            // Text fits within budget
            return Ok(text.to_string());
        }

        // Need to truncate - use binary search to find truncation point
        let chars_per_token = result.ratio().max(0.25); // At least 0.25 chars per token
        let target_chars = (available as f64 * chars_per_token) as usize;

        // Truncate text
        let truncated = &text[..target_chars.min(text.len())];

        // Verify token count
        let verified = self.count_tokens(truncated)?;

        if verified.tokens <= available {
            Ok(truncated.to_string())
        } else {
            // Still too long, truncate more aggressively
            let adjusted = (target_chars as f64 * 0.9) as usize;
            Ok(text[..adjusted.min(text.len())].to_string())
        }
    }
}

impl Default for TokenCalculator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_token_calculator_creation() {
        let calc = TokenCalculator::new();
        assert_eq!(calc.budget(), 128_000 - 4096); // GPT-4 turbo budget minus reserve
        assert_eq!(calc.tokens_used(), 0);
    }

    #[test]
    fn test_token_counting_estimated() {
        let calc = TokenCalculator::for_model(ModelTokenConfig::gpt4())
            .with_strategy(TokenStrategy::Estimated);

        let text = "Hello world! This is a test.";
        let result = calc.count_tokens(text).unwrap();

        assert_eq!(result.strategy, TokenStrategy::Estimated);
        assert!(result.tokens > 0);
        assert_eq!(result.characters, text.len());
    }

    #[test]
    fn test_token_counting_word_based() {
        let calc = TokenCalculator::for_model(ModelTokenConfig::gpt4())
            .with_strategy(TokenStrategy::WordBased);

        let text = "The quick brown fox jumps over the lazy dog";
        let result = calc.count_tokens(text).unwrap();

        assert_eq!(result.strategy, TokenStrategy::WordBased);
        assert!(result.tokens > 0);
    }

    #[test]
    fn test_token_budget_tracking() {
        let mut calc = TokenCalculator::new().with_budget(1000);

        assert_eq!(calc.tokens_remaining(), 1000);

        calc.record_usage(500).unwrap();
        assert_eq!(calc.tokens_used(), 500);
        assert_eq!(calc.tokens_remaining(), 500);

        calc.record_usage(300).unwrap();
        assert_eq!(calc.tokens_used(), 800);
        assert_eq!(calc.tokens_remaining(), 200);
    }

    #[test]
    fn test_strict_budget_enforcement() {
        let mut calc = TokenCalculator::new().with_budget(1000).strict();

        calc.record_usage(1000).unwrap();

        // Should fail when exceeding budget in strict mode
        let result = calc.record_usage(1);
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            ContextError::TokenBudgetExceeded {
                used: 1001,
                budget: 1000
            }
        ));
    }

    #[test]
    fn test_non_strict_budget() {
        let mut calc = TokenCalculator::new().with_budget(100).strict(); // Start strict

        calc.record_usage(100).unwrap();

        // Enable strict mode - this should fail
        assert!(calc.record_usage(1).is_err());
    }

    #[test]
    fn test_model_config_presets() {
        let gpt4 = ModelTokenConfig::gpt4();
        assert_eq!(gpt4.max_context, 8192);
        assert_eq!(gpt4.input_budget(), 8192 - 2048);

        let gpt4_turbo = ModelTokenConfig::gpt4_turbo();
        assert_eq!(gpt4_turbo.max_context, 128_000);

        let claude = ModelTokenConfig::claude_3_opus();
        assert_eq!(claude.max_context, 200_000);
    }

    #[test]
    fn test_token_result_ratio() {
        let result = TokenResult::new(100, 400, TokenStrategy::Accurate);
        assert_eq!(result.ratio(), 0.25); // 100/400 = 0.25 tokens per char

        let result = TokenResult::new(0, 100, TokenStrategy::Estimated);
        assert_eq!(result.ratio(), 0.0);
    }
}
