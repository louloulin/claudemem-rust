//! Context builder for assembling context from sections

use crate::config::ContextConfig;
use crate::error::Result;
use crate::formatters::FormatterType;
use crate::sections::{ContextSection, SectionContext};
use crate::token::TokenCalculator;

/// Context builder for assembling context
pub struct ContextBuilder {
    sections: Vec<Box<dyn ContextSection>>,
    config: ContextConfig,
    /// Token calculator for context size management
    /// Reserved for future token limit enforcement
    #[expect(dead_code, reason = "Reserved for v0.2.0 token limits")]
    calculator: TokenCalculator,
}

impl ContextBuilder {
    /// Create a new context builder
    pub fn new() -> Self {
        Self {
            sections: Vec::new(),
            config: ContextConfig::default(),
            calculator: TokenCalculator::new(),
        }
    }

    /// Create a new context builder with configuration
    pub fn with_config(config: ContextConfig) -> Self {
        Self {
            sections: Vec::new(),
            calculator: TokenCalculator::for_model(config.model.clone().into()),
            config,
        }
    }

    /// Add a section to the builder
    pub fn add_section(mut self, section: Box<dyn ContextSection>) -> Self {
        self.sections.push(section);
        self
    }

    /// Build the context
    pub fn build(&mut self) -> Result<String> {
        // Sort sections by priority
        self.sections.sort_by_key(|s| s.priority());

        let formatter = match self.config.format {
            crate::config::ContextFormat::Plain => FormatterType::Plain.create_formatter(),
            crate::config::ContextFormat::Markdown => FormatterType::Markdown.create_formatter(),
            crate::config::ContextFormat::Color => FormatterType::Color.create_formatter(),
            crate::config::ContextFormat::Json => FormatterType::Json.create_formatter(),
        };

        let mut ctx = SectionContext::new(&self.config.project, &self.config.session_id, formatter);

        let mut output = String::new();

        for section in &self.sections {
            if section.should_include(&ctx) {
                let content = section.build(&mut ctx)?;
                output.push_str(&content);
                output.push('\n');
            }
        }

        Ok(output)
    }
}

impl Default for ContextBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sections::{FooterSection, HeaderSection};

    #[test]
    fn test_context_builder_creation() {
        let builder = ContextBuilder::new();
        assert!(builder.sections.is_empty());
    }

    #[test]
    fn test_context_builder_with_config() {
        let config = ContextConfig::new();
        let builder = ContextBuilder::with_config(config);
        assert!(builder.sections.is_empty());
    }

    #[test]
    fn test_context_builder_add_section() {
        let builder = ContextBuilder::new().add_section(Box::new(HeaderSection::new()));

        assert_eq!(builder.sections.len(), 1);
    }
}
