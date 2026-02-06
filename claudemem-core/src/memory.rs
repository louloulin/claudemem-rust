//! Memory types for persistent learning (inspired by Ralph)

use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Classification of memory (pattern, decision, fix, context)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MemoryType {
    /// How this codebase does things (section: "## Patterns")
    #[default]
    Pattern,
    /// Why something was chosen (section: "## Decisions")
    Decision,
    /// Solution to a recurring problem (section: "## Fixes")
    Fix,
    /// Project-specific knowledge (section: "## Context")
    Context,
}

impl MemoryType {
    /// Returns the markdown section header name for this memory type
    pub fn section_name(&self) -> &'static str {
        match self {
            Self::Pattern => "Patterns",
            Self::Decision => "Decisions",
            Self::Fix => "Fixes",
            Self::Context => "Context",
        }
    }

    /// Returns the emoji associated with this memory type
    pub fn emoji(&self) -> &'static str {
        match self {
            Self::Pattern => "🔄",
            Self::Decision => "⚖️",
            Self::Fix => "🔧",
            Self::Context => "📍",
        }
    }
}

impl fmt::Display for MemoryType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pattern => write!(f, "pattern"),
            Self::Decision => write!(f, "decision"),
            Self::Fix => write!(f, "fix"),
            Self::Context => write!(f, "context"),
        }
    }
}

/// A single memory entry (inspired by Ralph's memory system)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Memory {
    /// Unique identifier (format: `mem-{timestamp}-{hex}`)
    pub id: String,

    /// Classification of this memory
    pub memory_type: MemoryType,

    /// The actual memory content (may contain newlines)
    pub content: String,

    /// Tags for categorization and search
    pub tags: Vec<String>,

    /// Creation date (format: YYYY-MM-DD)
    pub created: String,
}

impl Memory {
    /// Creates a new memory with a generated ID
    pub fn new(memory_type: MemoryType, content: String, tags: Vec<String>) -> Self {
        Self {
            id: Self::generate_id(),
            memory_type,
            content,
            tags,
            created: Utc::now().format("%Y-%m-%d").to_string(),
        }
    }

    /// Generates a unique memory ID
    ///
    /// Format: `mem-{unix_timestamp}-{4_hex_chars}`
    pub fn generate_id() -> String {
        use std::time::{SystemTime, UNIX_EPOCH};

        let duration = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("Time went backwards");

        let timestamp = duration.as_secs();
        let micros = duration.subsec_micros();
        let hex_suffix = format!("{:04x}", micros % 0x10000);

        format!("mem-{}-{}", timestamp, hex_suffix)
    }

    /// Returns true if this memory matches the given search query
    pub fn matches_query(&self, query: &str) -> bool {
        let query_lower = query.to_lowercase();
        self.content.to_lowercase().contains(&query_lower)
            || self
                .tags
                .iter()
                .any(|tag| tag.to_lowercase().contains(&query_lower))
    }

    /// Returns true if this memory has any of the specified tags
    pub fn has_any_tag(&self, tags: &[String]) -> bool {
        let tags_lower: Vec<String> = tags.iter().map(|t| t.to_lowercase()).collect();
        self.tags
            .iter()
            .any(|t| tags_lower.contains(&t.to_lowercase()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_memory_type_section_names() {
        assert_eq!(MemoryType::Pattern.section_name(), "Patterns");
        assert_eq!(MemoryType::Decision.section_name(), "Decisions");
        assert_eq!(MemoryType::Fix.section_name(), "Fixes");
        assert_eq!(MemoryType::Context.section_name(), "Context");
    }

    #[test]
    fn test_memory_type_emojis() {
        assert_eq!(MemoryType::Pattern.emoji(), "🔄");
        assert_eq!(MemoryType::Decision.emoji(), "⚖️");
        assert_eq!(MemoryType::Fix.emoji(), "🔧");
        assert_eq!(MemoryType::Context.emoji(), "📍");
    }

    #[test]
    fn test_memory_new() {
        let memory = Memory::new(
            MemoryType::Pattern,
            "Uses barrel exports".to_string(),
            vec!["imports".to_string(), "structure".to_string()],
        );

        assert!(memory.id.starts_with("mem-"));
        assert_eq!(memory.memory_type, MemoryType::Pattern);
        assert_eq!(memory.content, "Uses barrel exports");
        assert_eq!(memory.tags, vec!["imports", "structure"]);
    }

    #[test]
    fn test_memory_matches_query() {
        let memory = Memory {
            id: "mem-123-abcd".to_string(),
            memory_type: MemoryType::Pattern,
            content: "Uses barrel exports for modules".to_string(),
            tags: vec!["imports".to_string(), "structure".to_string()],
            created: "2025-01-20".to_string(),
        };

        assert!(memory.matches_query("barrel"));
        assert!(memory.matches_query("BARREL")); // case-insensitive
        assert!(memory.matches_query("imports"));
        assert!(!memory.matches_query("authentication"));
    }
}
