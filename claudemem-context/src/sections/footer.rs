//! Footer section for context building

use super::{ContextSection, SectionContext};
use crate::error::Result;

/// Footer section - provides closing information
#[derive(Debug, Clone)]
pub struct FooterSection {
    custom_text: Option<String>,
    include_stats: bool,
}

impl FooterSection {
    /// Creates a new footer section with default settings
    pub fn new() -> Self {
        Self {
            custom_text: None,
            include_stats: true,
        }
    }

    /// Sets custom text for the footer (builder pattern)
    pub fn with_custom_text(mut self, text: impl Into<String>) -> Self {
        self.custom_text = Some(text.into());
        self
    }

    /// Disables statistics in the footer (builder pattern)
    pub fn without_stats(mut self) -> Self {
        self.include_stats = false;
        self
    }
}

impl Default for FooterSection {
    fn default() -> Self {
        Self::new()
    }
}

impl ContextSection for FooterSection {
    fn name(&self) -> &str {
        "footer"
    }

    fn priority(&self) -> i32 {
        100 // Footer should be last
    }

    fn build(&self, ctx: &mut SectionContext) -> Result<String> {
        let mut output = String::new();

        output.push('\n');
        output.push_str(&ctx.formatter.format_separator('='));
        output.push('\n');

        output.push_str(&ctx.formatter.format_heading("Context Footer", 2));
        output.push('\n');

        if self.include_stats {
            output.push('\n');
            output.push_str(&ctx.formatter.format_label("Project"));
            output.push_str(": ");
            output.push_str(&ctx.project);
            output.push('\n');

            output.push_str(&ctx.formatter.format_label("Session"));
            output.push_str(": ");
            output.push_str(&ctx.session_id);
            output.push('\n');

            output.push_str(&ctx.formatter.format_label("Token Budget"));
            output.push_str(": ");
            output.push_str(&ctx.token_budget.to_string());
            output.push('\n');
        }

        if let Some(ref text) = self.custom_text {
            output.push('\n');
            output.push_str(&ctx.formatter.format_blockquote(text));
            output.push('\n');
        }

        output.push('\n');
        output.push_str(&ctx.formatter.format_separator('='));
        output.push('\n');

        Ok(output)
    }
}
