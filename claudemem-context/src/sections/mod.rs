//! Context sections for modular context building

use crate::error::{ContextError, Result};
use crate::formatters::{ContextFormatter, FormatterType};
use crate::token::TokenCalculator;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Trait for context sections
pub trait ContextSection: Send + Sync {
    fn name(&self) -> &str;
    fn priority(&self) -> i32 { 0 }
    fn build(&self, ctx: &mut SectionContext) -> Result<String>;
    fn should_include(&self, ctx: &SectionContext) -> bool { true }
}

/// Context passed to sections during building
pub struct SectionContext {
    pub project: String,
    pub session_id: String,
    pub metadata: HashMap<String, String>,
    pub token_budget: usize,
    pub token_calculator: TokenCalculator,
    pub formatter: Box<dyn ContextFormatter>,
    custom_data: HashMap<String, Box<dyn std::any::Any + Send + Sync>>,
}

impl SectionContext {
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

    pub fn set_custom_data<T: 'static + Send + Sync>(&mut self, key: impl Into<String>, value: T) {
        self.custom_data.insert(key.into(), Box::new(value));
    }

    pub fn get_custom_data<T: 'static>(&self, key: &str) -> Option<&T> {
        self.custom_data
            .get(key)
            .and_then(|v| v.downcast_ref::<T>())
    }

    pub fn update_budget(&mut self, tokens_used: usize) {
        self.token_budget = self.token_budget.saturating_sub(tokens_used);
    }

    pub fn with_token_budget(mut self, budget: usize) -> Self {
        self.token_budget = budget;
        self
    }

    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }

    pub fn is_budget_exceeded(&self) -> bool {
        self.token_budget == 0
    }
}

// Section implementations
mod header;
mod summary;
mod timeline;
mod footer;

pub use footer::FooterSection;
pub use header::HeaderSection;
pub use summary::SummarySection;
pub use timeline::{TimelineSection, ObservationEntry};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_section_context() {
        let formatter = FormatterType::Plain.create_formatter();
        let mut ctx = SectionContext::new("TestProject", "session-123", formatter)
            .with_token_budget(5000);

        assert_eq!(ctx.token_budget, 5000);

        ctx.update_budget(2000);
        assert_eq!(ctx.token_budget, 3000);
    }
}
