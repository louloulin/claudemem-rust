//! Context sections for modular context building

use crate::error::Result;
use crate::formatters::ContextFormatter;
use crate::token::TokenCalculator;
use std::collections::HashMap;

/// Trait for context sections
pub trait ContextSection: Send + Sync {
    /// Returns the name of this section
    fn name(&self) -> &str;
    /// Returns the priority for ordering sections (lower values first)
    fn priority(&self) -> i32 {
        0
    }
    /// Builds the section content and returns formatted output
    fn build(&self, ctx: &mut SectionContext) -> Result<String>;
    /// Determines if this section should be included based on context
    fn should_include(&self, _ctx: &SectionContext) -> bool {
        true
    }
}

/// Context passed to sections during building
pub struct SectionContext {
    /// Project name or identifier
    pub project: String,
    /// Unique session identifier
    pub session_id: String,
    /// Additional metadata for the section
    pub metadata: HashMap<String, String>,
    /// Maximum tokens allowed for this section
    pub token_budget: usize,
    /// Token calculator for estimating costs
    pub token_calculator: TokenCalculator,
    /// Formatter for output generation
    pub formatter: Box<dyn ContextFormatter>,
    /// Custom data storage for extensions
    custom_data: HashMap<String, Box<dyn std::any::Any + Send + Sync>>,
}

impl SectionContext {
    /// Creates a new section context with default token budget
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

    /// Stores custom data for extension use
    pub fn set_custom_data<T: 'static + Send + Sync>(&mut self, key: impl Into<String>, value: T) {
        self.custom_data.insert(key.into(), Box::new(value));
    }

    /// Retrieves custom data by key and type
    pub fn get_custom_data<T: 'static>(&self, key: &str) -> Option<&T> {
        self.custom_data
            .get(key)
            .and_then(|v| v.downcast_ref::<T>())
    }

    /// Updates the token budget by subtracting used tokens
    pub fn update_budget(&mut self, tokens_used: usize) {
        self.token_budget = self.token_budget.saturating_sub(tokens_used);
    }

    /// Sets a custom token budget (builder pattern)
    pub fn with_token_budget(mut self, budget: usize) -> Self {
        self.token_budget = budget;
        self
    }

    /// Adds metadata key-value pair (builder pattern)
    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }

    /// Checks if the token budget has been exhausted
    pub fn is_budget_exceeded(&self) -> bool {
        self.token_budget == 0
    }
}

// Section implementations
mod footer;
mod header;
mod summary;
mod timeline;

pub use footer::FooterSection;
pub use header::HeaderSection;
pub use summary::SummarySection;
pub use timeline::{ObservationEntry, TimelineSection};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formatters::FormatterType;

    #[test]
    fn test_section_context() {
        let formatter = FormatterType::Plain.create_formatter();
        let mut ctx =
            SectionContext::new("TestProject", "session-123", formatter).with_token_budget(5000);

        assert_eq!(ctx.token_budget, 5000);

        ctx.update_budget(2000);
        assert_eq!(ctx.token_budget, 3000);
    }
}
