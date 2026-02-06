//! Header section for context building

use super::{ContextSection, SectionContext};
use crate::error::Result;

/// Header section - provides context metadata and project information
#[derive(Debug, Clone)]
pub struct HeaderSection {
    /// Custom title
    custom_title: Option<String>,
    /// Include system info
    include_system_info: bool,
}

impl Default for HeaderSection {
    fn default() -> Self {
        Self {
            custom_title: None,
            include_system_info: false,
        }
    }
}

impl HeaderSection {
    /// Create a new header section
    pub fn new() -> Self {
        Self::default()
    }

    /// Set a custom title
    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.custom_title = Some(title.into());
        self
    }

    /// Include system information
    pub fn with_system_info(mut self) -> Self {
        self.include_system_info = true;
        self
    }

    /// Format the header based on formatter type
    fn format_header(&self,
        ctx: &SectionContext,
        title: &str,
    ) -> Result<String> {
        let mut output = String::new();

        // Add separator line
        output.push_str(&ctx.formatter.format_separator('='));
        output.push('\n');

        // Title
        output.push_str(&ctx.formatter.format_heading(title, 1));
        output.push('\n');

        // Project info
        if ctx.formatter.supports_metadata() {
            output.push_str(&ctx.formatter.format_label("Project"));
            output.push_str(": ");
            output.push_str(&ctx.project);
            output.push('\n');

            output.push_str(&ctx.formatter.format_label("Session"));
            output.push_str(": ");
            output.push_str(&ctx.session_id);
            output.push('\n');
        }

        // System info if requested
        if self.include_system_info {
            output.push('\n');
            output.push_str(&ctx.formatter.format_heading("System", 2));
            output.push('\n');

            // OS info
            output.push_str(&ctx.formatter.format_label("OS"));
            output.push_str(": ");
            output.push_str(std::env::consts::OS);
            output.push('\n');

            // Architecture
            output.push_str(&ctx.formatter.format_label("Architecture"));
            output.push_str(": ");
            output.push_str(std::env::consts::ARCH);
            output.push('\n');

            // Rust version (compile time)
            output.push_str(&ctx.formatter.format_label("Rust"));
            output.push_str(": ");
            output.push_str(env!("RUSTC_VERSION"));
            output.push('\n');
        }

        // Separator
        output.push('\n');
        output.push_str(&ctx.formatter.format_separator('='));
        output.push('\n');

        Ok(output)
    }
}

impl ContextSection for HeaderSection {
    fn name(&self) -> &str {
        "header"
    }

    fn priority(&self) -> i32 {
        -100 // Headers should come first
    }

    fn build(&self, ctx: &mut SectionContext) -> Result<String> {
        let title = self
            .custom_title
            .as_ref()
            .map(|t| t.as_str())
            .unwrap_or("Claude-Mem Context");

        self.format_header(ctx, title)
    }

    fn should_include(&self, _ctx: &SectionContext) -> bool {
        true // Always include header by default
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formatters::FormatterType;

    #[test]
    fn test_header_section_creation() {
        let header = HeaderSection::new();
        assert_eq!(header.name(), "header");
        assert_eq!(header.priority(), -100);
    }

    #[test]
    fn test_header_with_title() {
        let header = HeaderSection::new().with_title("Custom Title");
        assert_eq!(header.custom_title, Some("Custom Title".to_string()));
    }

    #[test]
    fn test_header_with_system_info() {
        let header = HeaderSection::new().with_system_info();
        assert!(header.include_system_info);
    }
}
