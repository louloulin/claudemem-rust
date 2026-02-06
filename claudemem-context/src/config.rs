//! Configuration management for Context Building System
//!
//! This module provides configuration loading and management for the
//! Context Building System, supporting multiple config sources including
//! files, environment variables, and defaults.

use crate::error::{ContextError, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

// Add dirs crate for home directory detection
use dirs;

/// Default configuration file names
pub const CONFIG_FILE_NAMES: &[&str] = &[
    ".claudemem.toml",
    "claudemem.toml",
    ".claudemem.yaml",
    "claudemem.yaml",
    ".claudemem.json",
    "claudemem.json",
];

/// Context format type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContextFormat {
    /// Plain text format
    Plain,
    /// Markdown format
    Markdown,
    /// ANSI-colored format (for terminal)
    Color,
    /// JSON format
    Json,
}

impl Default for ContextFormat {
    fn default() -> Self {
        Self::Markdown
    }
}

/// Section ordering strategy
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SectionOrder {
    /// Standard order: Header, Summary, Timeline, Footer
    Standard,
    /// Reverse timeline order
    Reverse,
    /// Summary first
    SummaryFirst,
    /// Custom order (use custom_order field)
    Custom,
}

impl Default for SectionOrder {
    fn default() -> Self {
        Self::Standard
    }
}

/// Timeline configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineConfig {
    /// Maximum number of observations to include
    pub max_observations: usize,
    /// Include observation metadata
    pub include_metadata: bool,
    /// Include observation tags
    pub include_tags: bool,
    /// Group observations by session
    pub group_by_session: bool,
    /// Maximum observations per session group
    pub max_per_session: usize,
}

impl Default for TimelineConfig {
    fn default() -> Self {
        Self {
            max_observations: 100,
            include_metadata: true,
            include_tags: true,
            group_by_session: true,
            max_per_session: 20,
        }
    }
}

/// Summary configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SummaryConfig {
    /// Maximum summary length in tokens
    pub max_tokens: usize,
    /// Include key points
    pub include_key_points: bool,
    /// Maximum number of key points
    pub max_key_points: usize,
    /// Include coverage statistics
    pub include_statistics: bool,
}

impl Default for SummaryConfig {
    fn default() -> Self {
        Self {
            max_tokens: 500,
            include_key_points: true,
            max_key_points: 10,
            include_statistics: true,
        }
    }
}

/// Header/Footer configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeaderFooterConfig {
    /// Include project name
    pub include_project: bool,
    /// Include session ID
    pub include_session_id: bool,
    /// Include timestamp
    pub include_timestamp: bool,
    /// Include token count
    pub include_token_count: bool,
    /// Custom header text
    pub custom_header: Option<String>,
    /// Custom footer text
    pub custom_footer: Option<String>,
}

impl Default for HeaderFooterConfig {
    fn default() -> Self {
        Self {
            include_project: true,
            include_session_id: true,
            include_timestamp: true,
            include_token_count: true,
            custom_header: None,
            custom_footer: None,
        }
    }
}

/// Context configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextConfig {
    /// Output format
    #[serde(default)]
    pub format: ContextFormat,

    /// Token budget
    #[serde(default = "default_token_budget")]
    pub token_budget: usize,

    /// Model name (for tokenizer selection)
    #[serde(default = "default_model")]
    pub model: String,

    /// Project name
    #[serde(default)]
    pub project: String,

    /// Session ID
    #[serde(default)]
    pub session_id: String,

    /// Section ordering
    #[serde(default)]
    pub section_order: SectionOrder,

    /// Custom section order (when section_order is Custom)
    pub custom_section_order: Option<Vec<String>>,

    /// Timeline section configuration
    #[serde(default)]
    pub timeline: TimelineConfig,

    /// Summary section configuration
    #[serde(default)]
    pub summary: SummaryConfig,

    /// Header/footer configuration
    #[serde(default)]
    pub header_footer: HeaderFooterConfig,

    /// Additional metadata
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,
}

fn default_token_budget() -> usize {
    32_000
}

fn default_model() -> String {
    "gpt-4-turbo".to_string()
}

impl Default for ContextConfig {
    fn default() -> Self {
        Self {
            format: ContextFormat::default(),
            token_budget: default_token_budget(),
            model: default_model(),
            project: String::new(),
            session_id: String::new(),
            section_order: SectionOrder::default(),
            custom_section_order: None,
            timeline: TimelineConfig::default(),
            summary: SummaryConfig::default(),
            header_footer: HeaderFooterConfig::default(),
            metadata: HashMap::new(),
        }
    }
}

impl ContextConfig {
    /// Create a new context configuration
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the output format
    pub fn with_format(mut self, format: ContextFormat) -> Self {
        self.format = format;
        self
    }

    /// Set the token budget
    pub fn with_token_budget(mut self, budget: usize) -> Self {
        self.token_budget = budget;
        self
    }

    /// Set the model
    pub fn with_model(mut self, model: impl Into<String>) -> Self {
        self.model = model.into();
        self
    }

    /// Set the section order
    pub fn with_section_order(mut self, order: SectionOrder) -> Self {
        self.section_order = order;
        self
    }

    /// Get the effective token budget
    pub fn effective_budget(&self) -> usize {
        // Reserve tokens for overhead
        const OVERHEAD_TOKENS: usize = 1000;
        self.token_budget.saturating_sub(OVERHEAD_TOKENS)
    }
}

/// Configuration loader
#[derive(Debug, Clone)]
pub struct ContextConfigLoader {
    /// Default configuration
    default_config: ContextConfig,
    /// Loaded configuration files
    loaded_files: Vec<PathBuf>,
}

impl Default for ContextConfigLoader {
    fn default() -> Self {
        Self {
            default_config: ContextConfig::default(),
            loaded_files: Vec::new(),
        }
    }
}

impl ContextConfigLoader {
    /// Create a new configuration loader
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the default configuration
    pub fn with_default_config(mut self, config: ContextConfig) -> Self {
        self.default_config = config;
        self
    }

    /// Load configuration from a file
    pub fn load_file(&mut self, path: &Path) -> Result<ContextConfig> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| ContextError::config(format!("Failed to read config file: {}", e)))?;

        let config = self.parse_config(&content, path)?;
        self.loaded_files.push(path.to_path_buf());

        Ok(config)
    }

    /// Parse configuration from string content
    fn parse_config(&self, content: &str, source: &Path) -> Result<ContextConfig> {
        let extension = source
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");

        match extension {
            "toml" => {
                toml::from_str(content)
                    .map_err(|e| ContextError::config(format!("TOML parse error: {}", e)))
            }
            "yaml" | "yml" => {
                serde_yaml::from_str(content)
                    .map_err(|e| ContextError::config(format!("YAML parse error: {}", e)))
            }
            "json" => {
                serde_json::from_str(content)
                    .map_err(|e| ContextError::config(format!("JSON parse error: {}", e)))
            }
            _ => Err(ContextError::config(format!(
                "Unsupported config file format: {}",
                extension
            ))),
        }
    }

    /// Load configuration from environment variables
    pub fn load_from_env(&self) -> Result<ContextConfig> {
        use std::env;

        let mut config = self.default_config.clone();

        // CLAUDEMEM_FORMAT
        if let Ok(format) = env::var("CLAUDEMEM_FORMAT") {
            config.format = match format.as_str() {
                "plain" => ContextFormat::Plain,
                "markdown" => ContextFormat::Markdown,
                "color" => ContextFormat::Color,
                "json" => ContextFormat::Json,
                _ => config.format,
            };
        }

        // CLAUDEMEM_TOKEN_BUDGET
        if let Ok(budget) = env::var("CLAUDEMEM_TOKEN_BUDGET") {
            if let Ok(budget) = budget.parse() {
                config.token_budget = budget;
            }
        }

        // CLAUDEMEM_MODEL
        if let Ok(model) = env::var("CLAUDEMEM_MODEL") {
            config.model = model;
        }

        Ok(config)
    }

    /// Load configuration from standard locations
    pub fn load(&mut self) -> Result<ContextConfig> {
        // Start with default config
        let mut config = self.default_config.clone();

        // Try to load from file in standard locations
        for file_name in CONFIG_FILE_NAMES {
            if let Ok(mut path) = std::env::current_dir() {
                path.push(file_name);
                if path.exists() {
                    config = self.load_file(&path)?;
                    break;
                }
            }

            // Check home directory
            if let Some(home) = dirs::home_dir() {
                let mut path = home;
                path.push(file_name);
                if path.exists() {
                    config = self.load_file(&path)?;
                    break;
                }
            }
        }

        // Override with environment variables
        let env_config = self.load_from_env()?;
        config = merge_configs(config, env_config);

        Ok(config)
    }

    /// Get the list of loaded configuration files
    pub fn loaded_files(&self) -> &[PathBuf] {
        &self.loaded_files
    }
}

/// Merge two configurations (second takes precedence)
fn merge_configs(base: ContextConfig, override_config: ContextConfig) -> ContextConfig {
    ContextConfig {
        format: if override_config.format != ContextFormat::Plain {
            override_config.format
        } else {
            base.format
        },
        token_budget: if override_config.token_budget != default_token_budget() {
            override_config.token_budget
        } else {
            base.token_budget
        },
        model: if !override_config.model.is_empty() && override_config.model != "gpt-4-turbo" {
            override_config.model
        } else {
            base.model
        },
        project: if !override_config.project.is_empty() {
            override_config.project
        } else {
            base.project
        },
        session_id: if !override_config.session_id.is_empty() {
            override_config.session_id
        } else {
            base.session_id
        },
        section_order: override_config.section_order,
        custom_section_order: override_config.custom_section_order.or(base.custom_section_order),
        timeline: override_config.timeline,
        summary: override_config.summary,
        header_footer: override_config.header_footer,
        metadata: {
            let mut merged = base.metadata;
            merged.extend(override_config.metadata);
            merged
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::token::ModelTokenConfig;

    #[test]
    fn test_config_defaults() {
        let config = ContextConfig::default();
        assert_eq!(config.token_budget, 32_000);
        assert_eq!(config.model, "gpt-4-turbo");
        assert!(matches!(config.format, ContextFormat::Markdown));
    }

    #[test]
    fn test_config_builder() {
        let config = ContextConfig::new()
            .with_format(ContextFormat::Plain)
            .with_token_budget(1000)
            .with_model("gpt-4");

        assert!(matches!(config.format, ContextFormat::Plain));
        assert_eq!(config.token_budget, 1000);
        assert_eq!(config.model, "gpt-4");
    }

    #[test]
    fn test_model_configs() {
        let gpt4 = ModelTokenConfig::gpt4();
        assert_eq!(gpt4.max_context, 8192);

        let turbo = ModelTokenConfig::gpt4_turbo();
        assert_eq!(turbo.max_context, 128_000);

        let claude = ModelTokenConfig::claude_3_opus();
        assert_eq!(claude.max_context, 200_000);
    }

    #[test]
    fn test_context_format_serialization() {
        let formats = vec![
            ContextFormat::Plain,
            ContextFormat::Markdown,
            ContextFormat::Color,
            ContextFormat::Json,
        ];

        for format in formats {
            let serialized = serde_json::to_string(&format).unwrap();
            let deserialized: ContextFormat = serde_json::from_str(&serialized).unwrap();
            assert_eq!(format, deserialized);
        }
    }
}
