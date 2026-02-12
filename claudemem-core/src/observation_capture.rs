//! Enhanced Observation Capture System
//!
//! Provides rich observation capture with:
//! - Complete tool call recording (parameters, results, timing)
//! - Automatic context capture (file paths, line numbers, environment)
//! - Rich metadata (tokens, costs, performance metrics)
//! - Builder pattern for fluent API

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;

use super::{Observation, ObservationType};

/// Tool call details for complete recording
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    /// Tool name (e.g., "Read", "Edit", "Bash")
    pub name: String,

    /// Tool parameters as JSON
    pub parameters: serde_json::Value,

    /// Tool result (if completed)
    pub result: Option<ToolResult>,

    /// Execution timing
    pub timing: Option<TimingInfo>,

    /// Tool status
    pub status: ToolStatus,
}

/// Tool execution result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    /// Result data
    pub data: serde_json::Value,

    /// Success indicator
    pub success: bool,

    /// Error message (if failed)
    pub error: Option<String>,
}

/// Timing information for operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimingInfo {
    /// Start time
    pub start: DateTime<Utc>,

    /// End time
    pub end: DateTime<Utc>,

    /// Duration in milliseconds
    pub duration_ms: u64,
}

impl TimingInfo {
    /// Create timing info from start time
    pub fn from_start(start: DateTime<Utc>) -> Self {
        let end = Utc::now();
        let duration = end - start;
        Self {
            start,
            end,
            duration_ms: duration.num_milliseconds() as u64,
        }
    }

    /// Create timing info from duration
    pub fn from_duration(duration: Duration) -> Self {
        let end = Utc::now();
        let start = end - chrono::Duration::from_std(duration).unwrap_or_default();
        Self {
            start,
            end,
            duration_ms: duration.as_millis() as u64,
        }
    }
}

/// Tool execution status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ToolStatus {
    /// Tool is pending execution
    Pending,

    /// Tool is currently running
    Running,

    /// Tool completed successfully
    Completed,

    /// Tool failed with error
    Failed,

    /// Tool was cancelled
    Cancelled,
}

/// Context information for observations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObservationContext {
    /// Working directory
    pub working_directory: Option<String>,

    /// File path (if relevant)
    pub file_path: Option<String>,

    /// Line number (if relevant)
    pub line_number: Option<u32>,

    /// Function/method name (if relevant)
    pub function_name: Option<String>,

    /// Environment variables snapshot
    pub environment: HashMap<String, String>,

    /// Git branch (if in git repo)
    pub git_branch: Option<String>,

    /// Git commit hash (if in git repo)
    pub git_commit: Option<String>,
}

impl Default for ObservationContext {
    fn default() -> Self {
        Self {
            working_directory: std::env::current_dir()
                .ok()
                .map(|p| p.to_string_lossy().to_string()),
            file_path: None,
            line_number: None,
            function_name: None,
            environment: HashMap::new(),
            git_branch: None,
            git_commit: None,
        }
    }
}

/// Performance metrics for observations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceMetrics {
    /// Token count (input + output)
    pub tokens: Option<TokenCount>,

    /// Estimated cost in dollars
    pub cost: Option<f64>,

    /// API latency in milliseconds
    pub api_latency_ms: Option<u64>,

    /// Memory usage in bytes
    pub memory_bytes: Option<u64>,

    /// Custom metrics
    pub custom: HashMap<String, f64>,
}

impl Default for PerformanceMetrics {
    fn default() -> Self {
        Self {
            tokens: None,
            cost: None,
            api_latency_ms: None,
            memory_bytes: None,
            custom: HashMap::new(),
        }
    }
}

/// Token count tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenCount {
    /// Input tokens
    pub input: u64,

    /// Output tokens
    pub output: u64,

    /// Total tokens
    pub total: u64,
}

impl TokenCount {
    /// Create new token count
    pub fn new(input: u64, output: u64) -> Self {
        Self {
            input,
            output,
            total: input + output,
        }
    }
}

/// Enhanced observation builder for rich capture
#[derive(Debug)]
pub struct ObservationBuilder {
    session_id: String,
    observation_type: ObservationType,
    content: String,
    metadata: HashMap<String, String>,
    tags: Vec<String>,
    tool_call: Option<ToolCall>,
    context: Option<ObservationContext>,
    performance: Option<PerformanceMetrics>,
    parent_id: Option<String>,
}

impl ObservationBuilder {
    /// Create new observation builder
    pub fn new(session_id: String, observation_type: ObservationType, content: String) -> Self {
        Self {
            session_id,
            observation_type,
            content,
            metadata: HashMap::new(),
            tags: Vec::new(),
            tool_call: None,
            context: None,
            performance: None,
            parent_id: None,
        }
    }

    /// Add metadata
    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }

    /// Add multiple metadata entries
    pub fn with_metadata_map(mut self, metadata: HashMap<String, String>) -> Self {
        self.metadata.extend(metadata);
        self
    }

    /// Add tag
    pub fn with_tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }

    /// Set tool call details
    pub fn with_tool_call(mut self, tool_call: ToolCall) -> Self {
        self.tool_call = Some(tool_call);
        self
    }

    /// Set context information
    pub fn with_context(mut self, context: ObservationContext) -> Self {
        self.context = Some(context);
        self
    }

    /// Set performance metrics
    pub fn with_performance(mut self, performance: PerformanceMetrics) -> Self {
        self.performance = Some(performance);
        self
    }

    /// Set parent observation ID (for hierarchies)
    pub fn with_parent(mut self, parent_id: impl Into<String>) -> Self {
        self.parent_id = Some(parent_id.into());
        self
    }

    /// Build the observation
    pub fn build(self) -> Observation {
        let mut observation = Observation::new(
            self.session_id,
            self.observation_type,
            self.content,
        );

        // Add base metadata
        observation.metadata = self.metadata;
        observation.tags = self.tags;

        // Add tool call metadata
        if let Some(tool_call) = &self.tool_call {
            observation.metadata.insert("tool_name".to_string(), tool_call.name.clone());
            observation.metadata.insert("tool_status".to_string(), format!("{:?}", tool_call.status));

            if let Some(timing) = &tool_call.timing {
                observation.metadata.insert("duration_ms".to_string(), timing.duration_ms.to_string());
            }

            // Store full tool call as JSON
            if let Ok(tool_json) = serde_json::to_string(tool_call) {
                observation.metadata.insert("tool_call".to_string(), tool_json);
            }
        }

        // Add context metadata
        if let Some(context) = &self.context {
            if let Some(wd) = &context.working_directory {
                observation.metadata.insert("working_directory".to_string(), wd.clone());
            }
            if let Some(fp) = &context.file_path {
                observation.metadata.insert("file_path".to_string(), fp.clone());
            }
            if let Some(line) = context.line_number {
                observation.metadata.insert("line_number".to_string(), line.to_string());
            }
            if let Some(func) = &context.function_name {
                observation.metadata.insert("function_name".to_string(), func.clone());
            }
            if let Some(branch) = &context.git_branch {
                observation.metadata.insert("git_branch".to_string(), branch.clone());
            }
            if let Some(commit) = &context.git_commit {
                observation.metadata.insert("git_commit".to_string(), commit.clone());
            }

            // Store full context as JSON
            if let Ok(ctx_json) = serde_json::to_string(context) {
                observation.metadata.insert("context".to_string(), ctx_json);
            }
        }

        // Add performance metadata
        if let Some(perf) = &self.performance {
            if let Some(tokens) = &perf.tokens {
                observation.metadata.insert("tokens_input".to_string(), tokens.input.to_string());
                observation.metadata.insert("tokens_output".to_string(), tokens.output.to_string());
                observation.metadata.insert("tokens_total".to_string(), tokens.total.to_string());
            }
            if let Some(cost) = perf.cost {
                observation.metadata.insert("cost_usd".to_string(), format!("{:.6}", cost));
            }
            if let Some(latency) = perf.api_latency_ms {
                observation.metadata.insert("api_latency_ms".to_string(), latency.to_string());
            }
            if let Some(memory) = perf.memory_bytes {
                observation.metadata.insert("memory_bytes".to_string(), memory.to_string());
            }

            // Store full performance as JSON
            if let Ok(perf_json) = serde_json::to_string(perf) {
                observation.metadata.insert("performance".to_string(), perf_json);
            }
        }

        // Add parent ID
        if let Some(parent_id) = self.parent_id {
            observation.metadata.insert("parent_id".to_string(), parent_id);
        }

        observation
    }
}

/// Convenience functions for creating common observations
pub struct ObservationFactory;

impl ObservationFactory {
    /// Create a tool call observation
    pub fn tool_call(
        session_id: String,
        tool_name: String,
        parameters: serde_json::Value,
        content: String,
    ) -> ObservationBuilder {
        let tool_call = ToolCall {
            name: tool_name.clone(),
            parameters,
            result: None,
            timing: None,
            status: ToolStatus::Pending,
        };

        ObservationBuilder::new(session_id, ObservationType::ToolCall, content)
            .with_tool_call(tool_call)
            .with_tag("tool")
            .with_tag(&tool_name)
    }

    /// Create a tool result observation
    pub fn tool_result(
        session_id: String,
        tool_name: String,
        result: serde_json::Value,
        success: bool,
        error: Option<String>,
    ) -> ObservationBuilder {
        let tool_result = ToolResult {
            data: result.clone(),
            success,
            error: error.clone(),
        };

        let tool_call = ToolCall {
            name: tool_name.clone(),
            parameters: serde_json::Value::Null,
            result: Some(tool_result),
            timing: None,
            status: if success {
                ToolStatus::Completed
            } else {
                ToolStatus::Failed
            },
        };

        let content = if success {
            serde_json::to_string(&result).unwrap_or_default()
        } else {
            error.unwrap_or_else(|| "Tool failed".to_string())
        };

        ObservationBuilder::new(session_id, ObservationType::ToolResult, content)
            .with_tool_call(tool_call)
            .with_tag("tool_result")
            .with_tag(&tool_name)
    }

    /// Create a user message observation
    pub fn user_message(session_id: String, content: String) -> ObservationBuilder {
        ObservationBuilder::new(session_id, ObservationType::UserMessage, content)
            .with_tag("user")
            .with_tag("message")
    }

    /// Create an assistant message observation
    pub fn assistant_message(session_id: String, content: String) -> ObservationBuilder {
        ObservationBuilder::new(session_id, ObservationType::AssistantMessage, content)
            .with_tag("assistant")
            .with_tag("message")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_timing_info_creation() {
        let start = Utc::now();
        let timing = TimingInfo::from_start(start);

        assert_eq!(timing.start, start);
        assert!(timing.duration_ms > 0 || timing.duration_ms == 0);
    }

    #[test]
    fn test_timing_info_from_duration() {
        let duration = Duration::from_millis(100);
        let timing = TimingInfo::from_duration(duration);

        assert_eq!(timing.duration_ms, 100);
    }

    #[test]
    fn test_token_count() {
        let tokens = TokenCount::new(100, 50);

        assert_eq!(tokens.input, 100);
        assert_eq!(tokens.output, 50);
        assert_eq!(tokens.total, 150);
    }

    #[test]
    fn test_observation_builder_basic() {
        let observation = ObservationBuilder::new(
            "sess-test".to_string(),
            ObservationType::UserMessage,
            "Hello".to_string(),
        )
        .with_metadata("key", "value")
        .with_tag("test")
        .build();

        assert_eq!(observation.session_id, "sess-test");
        assert_eq!(observation.content, "Hello");
        assert_eq!(observation.metadata.get("key"), Some(&"value".to_string()));
        assert!(observation.tags.contains(&"test".to_string()));
    }

    #[test]
    fn test_observation_builder_with_tool_call() {
        let tool_call = ToolCall {
            name: "Read".to_string(),
            parameters: serde_json::json!({"file": "test.rs"}),
            result: None,
            timing: None,
            status: ToolStatus::Running,
        };

        let observation = ObservationBuilder::new(
            "sess-test".to_string(),
            ObservationType::ToolCall,
            "Reading file".to_string(),
        )
        .with_tool_call(tool_call)
        .build();

        assert_eq!(observation.metadata.get("tool_name"), Some(&"Read".to_string()));
        assert_eq!(observation.metadata.get("tool_status"), Some(&"Running".to_string()));
    }

    #[test]
    fn test_observation_builder_with_context() {
        let context = ObservationContext {
            working_directory: Some("/home/user".to_string()),
            file_path: Some("src/main.rs".to_string()),
            line_number: Some(42),
            function_name: Some("main".to_string()),
            environment: HashMap::new(),
            git_branch: Some("main".to_string()),
            git_commit: Some("abc123".to_string()),
        };

        let observation = ObservationBuilder::new(
            "sess-test".to_string(),
            ObservationType::ToolUse,
            "Using tool".to_string(),
        )
        .with_context(context)
        .build();

        assert_eq!(observation.metadata.get("file_path"), Some(&"src/main.rs".to_string()));
        assert_eq!(observation.metadata.get("line_number"), Some(&"42".to_string()));
        assert_eq!(observation.metadata.get("git_branch"), Some(&"main".to_string()));
    }

    #[test]
    fn test_observation_builder_with_performance() {
        let performance = PerformanceMetrics {
            tokens: Some(TokenCount::new(100, 50)),
            cost: Some(0.001),
            api_latency_ms: Some(250),
            memory_bytes: Some(1024 * 1024),
            custom: HashMap::new(),
        };

        let observation = ObservationBuilder::new(
            "sess-test".to_string(),
            ObservationType::AssistantMessage,
            "Response".to_string(),
        )
        .with_performance(performance)
        .build();

        assert_eq!(observation.metadata.get("tokens_total"), Some(&"150".to_string()));
        assert_eq!(observation.metadata.get("api_latency_ms"), Some(&"250".to_string()));
    }

    #[test]
    fn test_observation_factory_tool_call() {
        let observation = ObservationFactory::tool_call(
            "sess-test".to_string(),
            "Edit".to_string(),
            serde_json::json!({"file": "test.rs", "content": "new code"}),
            "Editing file".to_string(),
        )
        .build();

        assert_eq!(observation.observation_type, ObservationType::ToolCall);
        assert!(observation.tags.contains(&"tool".to_string()));
        assert!(observation.tags.contains(&"Edit".to_string()));
    }

    #[test]
    fn test_observation_factory_tool_result() {
        let observation = ObservationFactory::tool_result(
            "sess-test".to_string(),
            "Read".to_string(),
            serde_json::json!({"content": "file contents"}),
            true,
            None,
        )
        .build();

        assert_eq!(observation.observation_type, ObservationType::ToolResult);
        assert!(observation.metadata.contains_key("tool_call"));
    }

    #[test]
    fn test_observation_factory_user_message() {
        let observation = ObservationFactory::user_message(
            "sess-test".to_string(),
            "Hello Claude".to_string(),
        )
        .build();

        assert_eq!(observation.observation_type, ObservationType::UserMessage);
        assert!(observation.tags.contains(&"user".to_string()));
    }

    #[test]
    fn test_observation_factory_assistant_message() {
        let observation = ObservationFactory::assistant_message(
            "sess-test".to_string(),
            "Hello!".to_string(),
        )
        .build();

        assert_eq!(observation.observation_type, ObservationType::AssistantMessage);
        assert!(observation.tags.contains(&"assistant".to_string()));
    }

    #[test]
    fn test_observation_builder_parent() {
        let observation = ObservationBuilder::new(
            "sess-test".to_string(),
            ObservationType::ToolResult,
            "Result".to_string(),
        )
        .with_parent("obs-parent-123")
        .build();

        assert_eq!(observation.metadata.get("parent_id"), Some(&"obs-parent-123".to_string()));
    }

    #[test]
    fn test_tool_status_serialization() {
        let status = ToolStatus::Completed;
        let json = serde_json::to_string(&status).unwrap();
        let parsed: ToolStatus = serde_json::from_str(&json).unwrap();
        assert_eq!(status, parsed);
    }

    #[test]
    fn test_observation_context_default() {
        let ctx = ObservationContext::default();

        // Should have working directory
        assert!(ctx.working_directory.is_some());
        // Others should be None
        assert!(ctx.file_path.is_none());
        assert!(ctx.line_number.is_none());
    }

    #[test]
    fn test_performance_metrics_default() {
        let perf = PerformanceMetrics::default();

        assert!(perf.tokens.is_none());
        assert!(perf.cost.is_none());
        assert!(perf.api_latency_ms.is_none());
    }
}
