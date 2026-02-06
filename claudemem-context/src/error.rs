//! Error types for the Context Building System

use thiserror::Error;

/// Result type for context operations
pub type Result<T> = std::result::Result<T, ContextError>;

/// Error types for context building operations
#[derive(Debug, Error)]
pub enum ContextError {
    /// Configuration loading error
    #[error("Configuration error: {0}")]
    ConfigError(String),

    /// Token calculation error
    #[error("Token calculation error: {0}")]
    TokenError(String),

    /// Formatting error
    #[error("Formatting error: {0}")]
    FormatError(String),

    /// Section building error
    #[error("Section error: {0}")]
    SectionError(String),

    /// Observation not found
    #[error("Observation not found: {0}")]
    ObservationNotFound(String),

    /// Invalid input
    #[error("Invalid input: {0}")]
    InvalidInput(String),

    /// Token budget exceeded
    #[error("Token budget exceeded: used {used} of {budget}")]
    TokenBudgetExceeded {
        /// Tokens used
        used: usize,
        /// Token budget
        budget: usize,
    },

    /// Content truncation error
    #[error("Content truncation failed: {0}")]
    TruncationError(String),

    /// JSON serialization error
    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),

    /// IO error
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

impl ContextError {
    /// Create a configuration error
    pub fn config(msg: impl Into<String>) -> Self {
        Self::ConfigError(msg.into())
    }

    /// Create a token error
    pub fn token(msg: impl Into<String>) -> Self {
        Self::TokenError(msg.into())
    }

    /// Create a formatting error
    pub fn format(msg: impl Into<String>) -> Self {
        Self::FormatError(msg.into())
    }

    /// Create a section error
    pub fn section(msg: impl Into<String>) -> Self {
        Self::SectionError(msg.into())
    }

    /// Create an invalid input error
    pub fn invalid_input(msg: impl Into<String>) -> Self {
        Self::InvalidInput(msg.into())
    }

    /// Returns true if this is a token budget exceeded error
    pub fn is_budget_exceeded(&self) -> bool {
        matches!(self, Self::TokenBudgetExceeded { .. })
    }

    /// Returns true if this is a configuration error
    pub fn is_config_error(&self) -> bool {
        matches!(self, Self::ConfigError(..))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_creation() {
        let err = ContextError::config("test error");
        assert!(err.is_config_error());

        let err = ContextError::token("token overflow");
        assert!(matches!(err, ContextError::TokenError(..)));

        let err = ContextError::invalid_input("bad input");
        assert!(matches!(err, ContextError::InvalidInput(..)));
    }

    #[test]
    fn test_budget_exceeded_error() {
        let err = ContextError::TokenBudgetExceeded {
            used: 1000,
            budget: 500,
        };

        assert!(err.is_budget_exceeded());

        let err_string = err.to_string();
        assert!(err_string.contains("1000"));
        assert!(err_string.contains("500"));
    }

    #[test]
    fn test_error_display() {
        let err = ContextError::format("format failed");
        let display = err.to_string();
        assert!(display.contains("Formatting error"));
        assert!(display.contains("format failed"));
    }
}
