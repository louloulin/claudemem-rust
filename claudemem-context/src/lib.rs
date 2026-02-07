//! Context Building System for Claude-Mem
//!
//! This crate provides the Context Building System for assembling, formatting,
//! and managing context for Claude interactions. It includes:
//!
//! - **ContextBuilder**: Main builder for constructing context from observations
//! - **Context Sections**: Modular context sections (Header, Summary, Timeline, Footer)
//! - **Context Formatters**: Output formatters (Color, Markdown, Plain)
//! - **TokenCalculator**: Token counting and budget management
//! - **ContextConfig**: Configuration loading and management
//! - **ObservationCompiler**: Compiles observations into context

#![warn(missing_docs)]
#![warn(rustdoc::broken_intra_doc_links)]

pub mod builder;
pub mod config;
pub mod error;
pub mod formatters;
pub mod sections;
pub mod token;

// Core types
pub use builder::ContextBuilder;
pub use config::{ContextConfig, ContextConfigLoader};
pub use error::{ContextError, Result};
pub use formatters::{
    ColorFormatter, ContextFormatter, FormatterType, MarkdownFormatter, PlainFormatter,
};
pub use sections::{ContextSection, FooterSection, HeaderSection, SummarySection, TimelineSection};
pub use token::TokenCalculator;

/// Version of the context building system
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Maximum default token budget for context
pub const DEFAULT_TOKEN_BUDGET: usize = 128_000; // 128k tokens

/// Default token budget for compressed/AI-ready context
pub const DEFAULT_COMPACT_TOKEN_BUDGET: usize = 32_000; // 32k tokens

/// Truncation indicator added when content is truncated
pub const TRUNCATION_INDICATOR: &str = "\n\n... (content truncated)";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version_constant() {
        assert!(!VERSION.is_empty());
    }

    #[test]
    fn test_token_budget_constants() {
        assert_eq!(DEFAULT_TOKEN_BUDGET, 128_000);
        assert_eq!(DEFAULT_COMPACT_TOKEN_BUDGET, 32_000);
    }
}
