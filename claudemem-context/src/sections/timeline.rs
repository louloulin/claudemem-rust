//! Timeline section for displaying observations in chronological order

use super::{ContextSection, SectionContext};
use crate::error::{ContextError, Result};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

/// Timeline section - displays observations in chronological order
#[derive(Debug, Clone)]
pub struct TimelineSection {
    /// Maximum number of observations to show
    max_observations: usize,
    /// Include observation metadata
    include_metadata: bool,
    /// Include observation tags
    include_tags: bool,
    /// Group observations by type
    group_by_type: bool,
    /// Reverse order (newest first)
    reverse_order: bool,
}

impl Default for TimelineSection {
    fn default() -> Self {
        Self {
            max_observations: 100,
            include_metadata: true,
            include_tags: true,
            group_by_type: false,
            reverse_order: true,
        }
    }
}

impl TimelineSection {
    /// Create a new timeline section
    pub fn new() -> Self {
        Self::default()
    }

    /// Set maximum number of observations
    pub fn with_max_observations(mut self, max: usize) -> Self {
        self.max_observations = max;
        self
    }

    /// Set whether to include metadata
    pub fn with_metadata(mut self, include: bool) -> Self {
        self.include_metadata = include;
        self
    }

    /// Set whether to include tags
    pub fn with_tags(mut self, include: bool) -> Self {
        self.include_tags = include;
        self
    }

    /// Set whether to group by type
    pub fn with_group_by_type(mut self, group: bool) -> Self {
        self.group_by_type = group;
        self
    }

    /// Set whether to reverse order (newest first)
    pub fn with_reverse_order(mut self, reverse: bool) -> Self {
        self.reverse_order = reverse;
        self
    }

    /// Format a single observation entry
    fn format_observation(
        &self,
        ctx: &SectionContext,
        obs: &ObservationEntry,
        index: usize,
    ) -> Result<String> {
        let mut output = String::new();

        // Observation number and timestamp
        output.push_str(&ctx.formatter.format_bullet_point(&format!("{}", index + 1)));
        output.push(' ');

        // Timestamp
        if ctx.formatter.supports_metadata() {
            let time_str = obs.timestamp.format("%Y-%m-%d %H:%M:%S UTC").to_string();
            output.push_str(&ctx.formatter.format_timestamp(&time_str));
            output.push(' ');
        }

        // Observation type
        output.push_str(&ctx.formatter.format_tag(&obs.obs_type));
        output.push('\n');

        // Content
        output.push_str(&ctx.formatter.format_blockquote(&obs.content));
        output.push('\n');

        // Metadata
        if self.include_metadata && !obs.metadata.is_empty() {
            output.push_str(&ctx.formatter.format_heading("Metadata", 4));
            output.push('\n');
            for (key, value) in &obs.metadata {
                output.push_str(&ctx.formatter.format_label(key));
                output.push_str(": ");
                output.push_str(value);
                output.push('\n');
            }
        }

        // Tags
        if self.include_tags && !obs.tags.is_empty() {
            output.push_str(&ctx.formatter.format_label("Tags"));
            output.push_str(": ");
            for (i, tag) in obs.tags.iter().enumerate() {
                if i > 0 {
                    output.push_str(", ");
                }
                output.push_str(&ctx.formatter.format_tag(tag));
            }
            output.push('\n');
        }

        output.push('\n');
        Ok(output)
    }
}

/// Observation entry for timeline display
#[derive(Debug, Clone)]
pub struct ObservationEntry {
    /// Observation ID
    pub id: String,
    /// Timestamp
    pub timestamp: DateTime<Utc>,
    /// Observation type
    pub obs_type: String,
    /// Content
    pub content: String,
    /// Metadata
    pub metadata: HashMap<String, String>,
    /// Tags
    pub tags: Vec<String>,
}

impl ObservationEntry {
    /// Create a new observation entry
    pub fn new(
        id: impl Into<String>,
        timestamp: DateTime<Utc>,
        obs_type: impl Into<String>,
        content: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            timestamp,
            obs_type: obs_type.into(),
            content: content.into(),
            metadata: HashMap::new(),
            tags: Vec::new(),
        }
    }

    /// Add metadata
    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }

    /// Add a tag
    pub fn with_tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }
}

impl ContextSection for TimelineSection {
    fn name(&self) -> &str {
        "timeline"
    }

    fn priority(&self) -> i32 {
        10 // Timeline is core content
    }

    fn build(&self, ctx: &mut SectionContext) -> Result<String> {
        let mut output = String::new();

        // Section header
        output.push_str(&ctx.formatter.format_heading("Timeline", 2));
        output.push('\n');
        output.push('\n');

        // Get observations from custom data
        let observations: Vec<ObservationEntry> = ctx
            .get_custom_data::<Vec<ObservationEntry>>("observations")
            .cloned()
            .unwrap_or_default();

        if observations.is_empty() {
            output.push_str(&ctx.formatter.format_italic("No observations recorded yet."));
            output.push('\n');
            return Ok(output);
        }

        // Sort observations
        let mut sorted_obs = observations;
        if self.reverse_order {
            sorted_obs.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        } else {
            sorted_obs.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
        }

        // Apply limit
        let limited_obs: Vec<_> = sorted_obs.into_iter().take(self.max_observations).collect();

        // Build timeline content
        for (i, obs) in limited_obs.iter().enumerate() {
            let formatted = self.format_observation(ctx, obs, i)?;
            output.push_str(&formatted);
        }

        // Show truncation notice if needed
        let total_obs = limited_obs.len();
        if total_obs >= self.max_observations {
            output.push_str(&ctx.formatter.format_italic(
                &format!(
                    "... ({} more observations not shown)",
                    total_obs.saturating_sub(self.max_observations)
                )
            ));
            output.push('\n');
        }

        Ok(output)
    }

    fn should_include(&self, ctx: &SectionContext) -> bool {
        // Always include timeline if there are observations
        ctx.get_custom_data::<Vec<ObservationEntry>>("observations")
            .map(|v| !v.is_empty())
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formatters::{FormatterType, ContextFormatter};

    fn create_test_formatter() -> Box<dyn ContextFormatter> {
        FormatterType::Plain.create_formatter()
    }

    fn create_test_context() -> SectionContext {
        SectionContext::new(
            "TestProject",
            "session-123",
            create_test_formatter(),
        )
    }

    #[test]
    fn test_timeline_section_creation() {
        let timeline = TimelineSection::new()
            .with_max_observations(50)
            .with_metadata(false)
            .with_tags(false);

        assert_eq!(timeline.max_observations, 50);
        assert!(!timeline.include_metadata);
        assert!(!timeline.include_tags);
    }

    #[test]
    fn test_observation_entry_creation() {
        let entry = ObservationEntry::new(
            "obs-123",
            Utc::now(),
            "ToolUse",
            "Read file content",
        )
        .with_metadata("tool", "Read")
        .with_metadata("file", "main.rs")
        .with_tag("debugging");

        assert_eq!(entry.id, "obs-123");
        assert_eq!(entry.obs_type, "ToolUse");
        assert_eq!(entry.metadata.get("tool"), Some(&"Read".to_string()));
        assert!(entry.tags.contains(&"debugging".to_string()));
    }

    #[test]
    fn test_section_context() {
        let mut ctx = create_test_context()
            .with_token_budget(5000)
            .with_metadata("key", "value");

        assert_eq!(ctx.token_budget, 5000);
        assert_eq!(ctx.metadata.get("key"), Some(&"value".to_string()));

        // Test custom data
        ctx.set_custom_data("test_key", vec!["a", "b", "c"]);
        let data: Option<&Vec<&str>> = ctx.get_custom_data("test_key");
        assert!(data.is_some());
        assert_eq!(data.unwrap().len(), 3);

        // Test budget updates
        ctx.update_budget(2000);
        assert_eq!(ctx.token_budget, 3000);
    }
}
