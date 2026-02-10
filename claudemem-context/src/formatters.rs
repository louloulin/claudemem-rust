//! Context formatters for output generation

/// Formatter types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatterType {
    /// Plain text output without formatting
    Plain,
    /// Markdown formatting with syntax support
    Markdown,
    /// ANSI-colored terminal output
    Color,
    /// JSON-structured output
    Json,
}

impl FormatterType {
    /// Creates a formatter instance for this type
    pub fn create_formatter(&self) -> Box<dyn ContextFormatter> {
        match self {
            FormatterType::Plain => Box::new(PlainFormatter::new()),
            FormatterType::Markdown => Box::new(MarkdownFormatter::new()),
            FormatterType::Color => Box::new(ColorFormatter::new()),
            FormatterType::Json => Box::new(JsonFormatter::new()),
        }
    }
}

/// Context formatter trait
pub trait ContextFormatter: Send + Sync {
    /// Formats a heading with the given level (1-6)
    fn format_heading(&self, text: &str, level: u8) -> String;
    /// Formats a bullet point item
    fn format_bullet_point(&self, text: &str) -> String;
    /// Formats a blockquote with > prefixes
    fn format_blockquote(&self, text: &str) -> String;
    /// Formats a label (key in key-value pair)
    fn format_label(&self, text: &str) -> String;
    /// Formats a tag or category marker
    fn format_tag(&self, text: &str) -> String;
    /// Formats a timestamp
    fn format_timestamp(&self, text: &str) -> String;
    /// Formats a separator line using the given character
    fn format_separator(&self, char: char) -> String;
    /// Formats text in italic style
    fn format_italic(&self, text: &str) -> String;
    /// Returns whether this formatter supports metadata
    fn supports_metadata(&self) -> bool {
        true
    }
}

/// Plain text formatter
pub struct PlainFormatter;

impl Default for PlainFormatter {
    fn default() -> Self {
        Self::new()
    }
}

impl PlainFormatter {
    /// Creates a new plain text formatter
    pub fn new() -> Self {
        Self
    }
}

impl ContextFormatter for PlainFormatter {
    fn format_heading(&self, text: &str, level: u8) -> String {
        let prefix = match level {
            1 => "=== ",
            2 => "--- ",
            3 => "### ",
            _ => "- ",
        };
        format!("{}{}", prefix, text)
    }

    fn format_bullet_point(&self, text: &str) -> String {
        format!("- {}", text)
    }

    fn format_blockquote(&self, text: &str) -> String {
        text.lines()
            .map(|line| format!("> {}", line))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn format_label(&self, text: &str) -> String {
        format!("{}:", text)
    }

    fn format_tag(&self, text: &str) -> String {
        text.to_string()
    }

    fn format_timestamp(&self, text: &str) -> String {
        format!("[{}]", text)
    }

    fn format_separator(&self, char: char) -> String {
        char.to_string().repeat(60)
    }

    fn format_italic(&self, text: &str) -> String {
        format!("*{}*", text)
    }
}

/// Markdown formatter
pub struct MarkdownFormatter;

impl Default for MarkdownFormatter {
    fn default() -> Self {
        Self::new()
    }
}

impl MarkdownFormatter {
    /// Creates a new markdown formatter
    pub fn new() -> Self {
        Self
    }
}

impl ContextFormatter for MarkdownFormatter {
    fn format_heading(&self, text: &str, level: u8) -> String {
        let hashes = "#".repeat(level as usize);
        format!("{} {}", hashes, text)
    }

    fn format_bullet_point(&self, text: &str) -> String {
        format!("- {}", text)
    }

    fn format_blockquote(&self, text: &str) -> String {
        text.lines()
            .map(|line| format!("> {}", line))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn format_label(&self, text: &str) -> String {
        format!("**{}**:", text)
    }

    fn format_tag(&self, text: &str) -> String {
        format!("`{}`", text)
    }

    fn format_timestamp(&self, text: &str) -> String {
        format!("*{}*", text)
    }

    fn format_separator(&self, _: char) -> String {
        "---".to_string()
    }

    fn format_italic(&self, text: &str) -> String {
        format!("*{}*", text)
    }
}

/// ANSI Color formatter
pub struct ColorFormatter;

impl Default for ColorFormatter {
    fn default() -> Self {
        Self::new()
    }
}

impl ColorFormatter {
    /// Creates a new ANSI color formatter
    pub fn new() -> Self {
        Self
    }
}

impl ContextFormatter for ColorFormatter {
    fn format_heading(&self, text: &str, level: u8) -> String {
        let color = match level {
            1 => "\x1b[1;36m", // Cyan bold
            2 => "\x1b[1;34m", // Blue bold
            3 => "\x1b[1;32m", // Green bold
            _ => "\x1b[1m",    // Bold
        };
        format!("{}{}\x1b[0m", color, text)
    }

    fn format_bullet_point(&self, text: &str) -> String {
        format!("\x1b[33m•\x1b[0m {}", text)
    }

    fn format_blockquote(&self, text: &str) -> String {
        text.lines()
            .map(|line| format!("\x1b[2m│ {}\x1b[0m", line))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn format_label(&self, text: &str) -> String {
        format!("\x1b[1;37m{}:\x1b[0m", text)
    }

    fn format_tag(&self, text: &str) -> String {
        format!("\x1b[7;36m {} \x1b[0m", text)
    }

    fn format_timestamp(&self, text: &str) -> String {
        format!("\x1b[2;37m[{}]\x1b[0m", text)
    }

    fn format_separator(&self, _char: char) -> String {
        format!("\x1b[2m{}\x1b[0m", "─".repeat(60))
    }

    fn format_italic(&self, text: &str) -> String {
        format!("\x1b[3m{}\x1b[0m", text)
    }
}

/// JSON formatter
pub struct JsonFormatter;

impl Default for JsonFormatter {
    fn default() -> Self {
        Self::new()
    }
}

impl JsonFormatter {
    /// Creates a new JSON formatter
    pub fn new() -> Self {
        Self
    }
}

impl ContextFormatter for JsonFormatter {
    fn format_heading(&self, text: &str, level: u8) -> String {
        format!(
            "{{\"type\":\"heading\",\"level\":{},\"text\":\"{}\"}}",
            level,
            escape_json(text)
        )
    }

    fn format_bullet_point(&self, text: &str) -> String {
        format!("{{\"type\":\"bullet\",\"text\":\"{}\"}}", escape_json(text))
    }

    fn format_blockquote(&self, text: &str) -> String {
        format!(
            "{{\"type\":\"blockquote\",\"text\":\"{}\"}}",
            escape_json(text)
        )
    }

    fn format_label(&self, text: &str) -> String {
        format!("{{\"type\":\"label\",\"text\":\"{}\"}}", escape_json(text))
    }

    fn format_tag(&self, text: &str) -> String {
        format!("{{\"type\":\"tag\",\"text\":\"{}\"}}", escape_json(text))
    }

    fn format_timestamp(&self, text: &str) -> String {
        format!(
            "{{\"type\":\"timestamp\",\"text\":\"{}\"}}",
            escape_json(text)
        )
    }

    fn format_separator(&self, _char: char) -> String {
        r#"{"type":"separator"}"#.to_string()
    }

    fn format_italic(&self, text: &str) -> String {
        format!("{{\"type\":\"italic\",\"text\":\"{}\"}}", escape_json(text))
    }
}

fn escape_json(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('\"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plain_formatter() {
        let f = PlainFormatter::new();
        assert_eq!(f.format_heading("Title", 1), "=== Title");
        assert_eq!(f.format_bullet_point("item"), "- item");
    }

    #[test]
    fn test_markdown_formatter() {
        let f = MarkdownFormatter::new();
        assert_eq!(f.format_heading("Title", 1), "# Title");
        assert_eq!(f.format_heading("Subtitle", 2), "## Subtitle");
    }

    #[test]
    fn test_formatter_type() {
        let plain = FormatterType::Plain.create_formatter();
        assert_eq!(plain.format_heading("Test", 1), "=== Test");
    }
}
