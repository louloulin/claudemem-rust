//! Context sections for modular context building
//!
//! This module provides different context sections that can be composed
//! together to form a complete context for Claude interactions.

use crate::error::{ContextError, Result};
use crate::formatters::{ContextFormatter, FormatterType};
use crate::token::TokenCalculator;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Trait for context sections
///
/// All context sections implement this trait, providing a consistent interface
/// for building and formatting context sections.
pub trait ContextSection: Send + Sync {
    /// Get the section name
    fn name(&self) -> &str;

    /// Get the section priority (lower = higher priority)
    fn priority(&self) -> i32 {
        0
    }

    /// Build the section content
    fn build(&self, ctx: &mut SectionContext) -> Result<String>;

    /// Get estimated token count for this section
    fn estimate_tokens(&self, ctx: &SectionContext) -> Result<usize> {
        let content = self.build(ctx)?;
        let calc = TokenCalculator::new().with_strategy(crate::token::TokenStrategy::Estimated);
        Ok(calc.count_tokens(&content)?.tokens)
    }

    /// Check if this section should be included
    fn should_include(&self, ctx: &SectionContext) -> bool {
        let _ = ctx;
        true
    }

    /// Get section metadata
    fn metadata(&self) -> HashMap<String, String> {
        HashMap::new()
    }
}

/// Context passed to sections during building
#[derive(Debug)]
pub struct SectionContext {
    /// Project name
    pub project: String,
    /// Session ID
    pub session_id: String,
    /// Session metadata
    pub metadata: HashMap<String, String>,
    /// Token budget remaining
    pub token_budget: usize,
    /// Token calculator
    pub token_calculator: TokenCalculator,
    /// Formatter to use
    pub formatter: Box<dyn ContextFormatter>,
    /// Custom data for sections
    custom_data: HashMap<String, Box<dyn std::any::Any>>,
}

impl SectionContext {
    /// Create a new section context
    pub fn new(
        project: impl Into<String>,
        session_id: impl Into<String>,
        formatter: Box<dyn ContextFormatter>,
    ) -> Self {
        let calc = TokenCalculator::new();
        let budget = calc.tokens_remaining();

        Self {
            project: project.into(),
            session_id: session_id.into(),
            metadata: HashMap::new(),
            token_budget: budget,
            token_calculator: calc,
            formatter,
            custom_data: HashMap::new(),
        }
    }

    /// Set the token budget
    pub fn with_token_budget(mut self, budget: usize) -> Self {
        self.token_budget = budget;
        self
    }

    /// Add metadata
    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }

    /// Set custom data
    pub fn set_custom_data<T: 'static>(&mut self, key: impl Into<String>, value: T) {
        self.custom_data.insert(key.into(), Box::new(value));
    }

    /// Get custom data
    pub fn get_custom_data<T: 'static>(&self, key: &str) -> Option<&T> {
        self.custom_data
            .get(key)
            .and_then(|v| v.downcast_ref::<T>())
    }

    /// Update token budget
    pub fn update_budget(&mut self, tokens_used: usize) {
        self.token_budget = self.token_budget.saturating_sub(tokens_used);
    }

    /// Check if budget is exceeded
    pub fn is_budget_exceeded(&self) -> bool {
        self.token_budget == 0
    }
}

// Re-export section implementations
mod header;
mod summary;
mod timeline;
mod footer;

pub use footer::FooterSection;
pub use header::HeaderSection;
pub use summary::SummarySection;
pub use timeline::TimelineSection;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_section_context_creation() {
        let formatter = FormatterType::Plain.create_formatter();
        let ctx = SectionContext::new(
            "TestProject",
            "session-123",
            formatter,
        );

        assert_eq!(ctx.project, "TestProject");
        assert_eq!(ctx.session_id, "session-123");
    }

    #[test]
    fn test_section_context_budget() {
        let formatter = FormatterType::Plain.create_formatter();
        let mut ctx = SectionContext::new(
            "TestProject",
            "session-123",
            formatter,
        )
        .with_token_budget(5000);

        assert_eq!(ctx.token_budget, 5000);
        assert!(!ctx.is_budget_exceeded());

        ctx.update_budget(2000);
        assert_eq!(ctx.token_budget, 3000);

        ctx.update_budget(3000);
        assert_eq!(ctx.token_budget, 0);
        assert!(ctx.is_budget_exceeded());

        // Should not go negative
        ctx.update_budget(100);
        assert_eq!(ctx.token_budget, 0);
    }

    #[test]
    fn test_model_token_config() {
        let gpt4 = ModelTokenConfig::gpt4();
        assert_eq!(gpt4.max_context, 8192);
        assert_eq!(gpt4.input_budget(), 8192 - 2048);

        let turbo = ModelTokenConfig::gpt4_turbo();
        assert_eq!(turbo.max_context, 128_000);

        let claude = ModelTokenConfig::claude_3_opus();
        assert_eq!(claude.max_context, 200_000);
    }

    #[test]
    fn test_token_result() {
        let result = TokenResult::new(100, 400, TokenStrategy::Accurate);
        assert_eq!(result.tokens, 100);
        assert_eq!(result.characters, 400);
        assert_eq!(result.strategy, TokenStrategy::Accurate);
        assert_eq!(result.ratio(), 0.25);
    }
}
