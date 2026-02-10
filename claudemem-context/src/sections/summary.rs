//! Summary section for context building

use super::{ContextSection, SectionContext};
use crate::error::Result;

/// Summary section - provides an overview and key points
#[derive(Debug, Clone)]
pub struct SummarySection {
    content: String,
    key_points: Vec<String>,
}

impl SummarySection {
    /// Creates a new summary section with the given content
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            key_points: Vec::new(),
        }
    }

    /// Adds a key point to the summary (builder pattern)
    pub fn with_key_point(mut self, point: impl Into<String>) -> Self {
        self.key_points.push(point.into());
        self
    }
}

impl ContextSection for SummarySection {
    fn name(&self) -> &str {
        "summary"
    }

    fn priority(&self) -> i32 {
        -50 // After header
    }

    fn build(&self, ctx: &mut SectionContext) -> Result<String> {
        let mut output = String::new();

        output.push_str(&ctx.formatter.format_heading("Summary", 2));
        output.push('\n');
        output.push('\n');

        output.push_str(&ctx.formatter.format_blockquote(&self.content));
        output.push('\n');

        if !self.key_points.is_empty() {
            output.push('\n');
            output.push_str(&ctx.formatter.format_heading("Key Points", 3));
            output.push('\n');

            for point in &self.key_points {
                output.push_str(&ctx.formatter.format_bullet_point(point));
                output.push('\n');
            }
        }

        output.push('\n');
        Ok(output)
    }
}
