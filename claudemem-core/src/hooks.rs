//! Hook system for context building lifecycle events
//!
//! Hooks allow external code to intercept and modify behavior at specific points
//! during the context building process. Inspired by Claude Code's hook system.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use thiserror::Error;

/// Error type for hook operations
#[derive(Debug, Error)]
pub enum HookError {
    #[error("Hook execution failed: {0}")]
    ExecutionFailed(String),
    #[error("Hook not found: {0}")]
    NotFound(String),
    #[error("Hook registration failed: {0}")]
    RegistrationFailed(String),
    #[error("Invalid hook configuration: {0}")]
    InvalidConfiguration(String),
    #[error("JSON serialization failed: {0}")]
    SerializationError(#[from] serde_json::Error),
}

/// Result type for hook operations
pub type Result<T> = std::result::Result<T, HookError>;

/// Hook type - defines when a hook is triggered during context building
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HookType {
    /// Before context assembly begins
    BeforeContext,
    /// After context assembly completes
    AfterContext,
    /// Before context is injected into prompt
    BeforeInject,
    /// After context is injected into prompt
    AfterInject,
    /// When an error occurs during context building
    OnError,
}

impl HookType {
    /// Returns all hook types in execution order
    pub fn all() -> Vec<Self> {
        vec![
            Self::BeforeContext,
            Self::AfterContext,
            Self::BeforeInject,
            Self::AfterInject,
            Self::OnError,
        ]
    }

    /// Returns the event name for this hook type
    pub fn event_name(&self) -> &'static str {
        match self {
            Self::BeforeContext => "before-context",
            Self::AfterContext => "after-context",
            Self::BeforeInject => "before-inject",
            Self::AfterInject => "after-inject",
            Self::OnError => "on-error",
        }
    }
}

/// Hook response - controls execution flow after hook runs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[derive(Default)]
pub enum HookResponse {
    /// Continue with normal execution
    #[default]
    Continue,
    /// Halt execution (stop context building)
    Halt {
        /// Reason for halting
        reason: String,
    },
    /// Continue with modified data
    Modified {
        /// Modified context data (JSON)
        data: serde_json::Value,
    },
}

impl HookResponse {
    /// Creates a continue response
    pub fn continue_() -> Self {
        Self::Continue
    }

    /// Creates a halt response
    pub fn halt(reason: impl Into<String>) -> Self {
        Self::Halt {
            reason: reason.into(),
        }
    }

    /// Creates a modified response with data
    pub fn modified(data: impl Serialize) -> Result<Self> {
        Ok(Self::Modified {
            data: serde_json::to_value(data)?,
        })
    }

    /// Returns true if this response continues execution
    pub fn should_continue(&self) -> bool {
        matches!(self, Self::Continue | Self::Modified { .. })
    }

    /// Returns true if this response halts execution
    pub fn should_halt(&self) -> bool {
        matches!(self, Self::Halt { .. })
    }
}


/// Hook execution context - provides data to hook functions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HookContext {
    /// Hook type being executed
    pub hook_type: HookType,

    /// Session ID
    pub session_id: String,

    /// Project name
    pub project: String,

    /// Context data (varies by hook type)
    pub data: serde_json::Value,

    /// Timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,

    /// Optional error (for OnError hooks)
    pub error: Option<String>,
}

impl HookContext {
    /// Creates a new hook context
    pub fn new(
        hook_type: HookType,
        session_id: String,
        project: String,
        data: impl Serialize,
    ) -> Result<Self> {
        Ok(Self {
            hook_type,
            session_id,
            project,
            data: serde_json::to_value(data)?,
            timestamp: chrono::Utc::now(),
            error: None,
        })
    }

    /// Creates a hook context for error handling
    pub fn with_error(
        hook_type: HookType,
        session_id: String,
        project: String,
        error: impl Into<String>,
    ) -> Self {
        Self {
            hook_type,
            session_id,
            project,
            data: serde_json::json!({}),
            timestamp: chrono::Utc::now(),
            error: Some(error.into()),
        }
    }

    /// Gets a value from the context data
    pub fn get<T: for<'de> Deserialize<'de>>(&self, key: &str) -> Option<T> {
        self.data
            .get(key)
            .and_then(|v| serde_json::from_value(v.clone()).ok())
    }
}

/// Hook function type
pub type HookFunction = Box<dyn Fn(HookContext) -> Result<HookResponse> + Send + Sync>;

/// Hook definition
pub struct Hook {
    /// Unique hook identifier
    pub id: String,

    /// Hook type
    pub hook_type: HookType,

    /// Hook name
    pub name: String,

    /// Hook description
    pub description: Option<String>,

    /// Hook function to execute
    pub function: Option<HookFunction>,

    /// Hook priority (higher = executed earlier)
    pub priority: i32,

    /// Whether this hook is enabled
    pub enabled: bool,
}

impl Hook {
    /// Creates a new hook
    pub fn new(id: String, hook_type: HookType, name: String, function: HookFunction) -> Self {
        Self {
            id,
            hook_type,
            name,
            description: None,
            function: Some(function),
            priority: 0,
            enabled: true,
        }
    }

    /// Sets the hook description
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the hook priority
    pub fn with_priority(mut self, priority: i32) -> Self {
        self.priority = priority;
        self
    }

    /// Sets whether the hook is enabled
    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Executes the hook with the given context
    pub fn execute(&self, context: HookContext) -> Result<HookResponse> {
        if !self.enabled {
            return Ok(HookResponse::continue_());
        }

        if let Some(ref func) = self.function {
            func(context)
        } else {
            Ok(HookResponse::continue_())
        }
    }
}

/// Hook registry - manages registered hooks
#[derive(Default)]
pub struct HookRegistry {
    hooks: HashMap<String, Hook>,
}

impl HookRegistry {
    /// Creates a new hook registry
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a hook
    pub fn register(&mut self, hook: Hook) -> Result<()> {
        let id = hook.id.clone();
        self.hooks.insert(id, hook);
        Ok(())
    }

    /// Unregisters a hook by ID
    pub fn unregister(&mut self, id: &str) -> Result<()> {
        self.hooks
            .remove(id)
            .ok_or_else(|| HookError::NotFound(id.to_string()))?;
        Ok(())
    }

    /// Gets a hook by ID
    pub fn get(&self, id: &str) -> Option<&Hook> {
        self.hooks.get(id)
    }

    /// Gets all hooks of a specific type, sorted by priority (descending)
    /// Returns all hooks regardless of enabled state
    pub fn get_by_type(&self, hook_type: HookType) -> Vec<&Hook> {
        let mut hooks: Vec<&Hook> = self
            .hooks
            .values()
            .filter(|h| h.hook_type == hook_type)
            .collect();

        hooks.sort_by(|a, b| b.priority.cmp(&a.priority));
        hooks
    }

    /// Gets all enabled hooks of a specific type, sorted by priority (descending)
    pub fn get_enabled_by_type(&self, hook_type: HookType) -> Vec<&Hook> {
        let mut hooks: Vec<&Hook> = self
            .hooks
            .values()
            .filter(|h| h.hook_type == hook_type && h.enabled)
            .collect();

        hooks.sort_by(|a, b| b.priority.cmp(&a.priority));
        hooks
    }

    /// Lists all registered hook IDs
    pub fn list(&self) -> Vec<String> {
        self.hooks.keys().cloned().collect()
    }

    /// Clears all hooks
    pub fn clear(&mut self) {
        self.hooks.clear();
    }
}

/// Result of executing a single hook
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HookExecutionResult {
    /// Hook ID
    pub hook_id: String,

    /// Hook name
    pub hook_name: String,

    /// Whether the hook was skipped
    pub skipped: bool,

    /// The response from the hook
    pub response: Option<HookResponse>,

    /// Error if hook execution failed
    pub error: Option<String>,

    /// Execution time in milliseconds
    pub execution_time_ms: u64,
}

/// Result of executing hooks of a specific type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HooksExecutionSummary {
    /// Hook type being executed
    pub hook_type: HookType,

    /// Number of hooks that were executed
    pub executed_count: usize,

    /// Number of hooks that were skipped
    pub skipped_count: usize,

    /// Number of hooks that failed
    pub failed_count: usize,

    /// Final response (halts execution if present)
    pub final_response: Option<HookResponse>,

    /// Individual hook results
    pub hook_results: Vec<HookExecutionResult>,

    /// Total execution time in milliseconds
    pub total_time_ms: u64,
}

/// Hook configuration - deserializable from config files
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HookConfig {
    /// Unique hook identifier
    pub id: String,

    /// Hook type
    #[serde(rename = "type")]
    pub hook_type: HookType,

    /// Hook name
    pub name: String,

    /// Hook description
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Hook priority (higher = executed earlier)
    #[serde(default = "default_priority")]
    pub priority: i32,

    /// Whether this hook is enabled
    #[serde(default = "default_enabled")]
    pub enabled: bool,
}

fn default_priority() -> i32 {
    0
}

fn default_enabled() -> bool {
    true
}

/// Hooks configuration file format
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HooksConfigFile {
    /// List of hook configurations
    pub hooks: Vec<HookConfig>,
}

/// Hook configuration manager - loads hooks from config files
pub struct HookConfigurationManager;

impl HookConfigurationManager {
    /// Creates a new hook configuration manager
    pub fn new() -> Self {
        Self
    }

    /// Loads hooks from a TOML file
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<HooksConfigFile> {
        let path = path.as_ref();
        let content = fs::read_to_string(path).map_err(|e| {
            HookError::InvalidConfiguration(format!(
                "Failed to read file {}: {}",
                path.display(),
                e
            ))
        })?;

        // Parse TOML
        let config: HooksConfigFile = toml::from_str(&content).map_err(|e| {
            HookError::InvalidConfiguration(format!(
                "Failed to parse TOML from {}: {}",
                path.display(),
                e
            ))
        })?;

        // Validate configuration
        Self::validate_config(&config)?;

        Ok(config)
    }

    /// Loads hooks from a directory (all .toml files)
    pub fn load_from_directory<P: AsRef<Path>>(path: P) -> Result<Vec<HooksConfigFile>> {
        let path = path.as_ref();

        if !path.exists() {
            return Err(HookError::InvalidConfiguration(format!(
                "Directory does not exist: {}",
                path.display()
            )));
        }

        if !path.is_dir() {
            return Err(HookError::InvalidConfiguration(format!(
                "Path is not a directory: {}",
                path.display()
            )));
        }

        let mut configs = Vec::new();

        let entries = fs::read_dir(path).map_err(|e| {
            HookError::InvalidConfiguration(format!(
                "Failed to read directory {}: {}",
                path.display(),
                e
            ))
        })?;

        for entry in entries {
            let entry = entry.map_err(|e| {
                HookError::InvalidConfiguration(format!("Failed to read directory entry: {}", e))
            })?;

            let file_path = entry.path();

            // Only load .toml files
            if file_path.extension().and_then(|s| s.to_str()) == Some("toml") {
                match Self::load_from_file(&file_path) {
                    Ok(config) => configs.push(config),
                    Err(e) => {
                        tracing::warn!(
                            "Failed to load hook config from {}: {}",
                            file_path.display(),
                            e
                        );
                        // Continue loading other files
                    }
                }
            }
        }

        Ok(configs)
    }

    /// Validates a hook configuration
    pub fn validate_config(config: &HooksConfigFile) -> Result<()> {
        let mut seen_ids = HashMap::new();

        for (index, hook_config) in config.hooks.iter().enumerate() {
            // Validate ID is not empty
            if hook_config.id.is_empty() {
                return Err(HookError::InvalidConfiguration(format!(
                    "Hook at index {} has empty ID",
                    index
                )));
            }

            // Validate ID uniqueness
            if let Some(prev_index) = seen_ids.get(&hook_config.id) {
                return Err(HookError::InvalidConfiguration(format!(
                    "Duplicate hook ID '{}' at index {} (previously seen at index {})",
                    hook_config.id, index, prev_index
                )));
            }
            seen_ids.insert(hook_config.id.clone(), index);

            // Validate name is not empty
            if hook_config.name.is_empty() {
                return Err(HookError::InvalidConfiguration(format!(
                    "Hook '{}' has empty name",
                    hook_config.id
                )));
            }

            // Validate priority is reasonable
            if hook_config.priority < -1000 || hook_config.priority > 1000 {
                return Err(HookError::InvalidConfiguration(format!(
                    "Hook '{}' has priority out of range [-1000, 1000]: {}",
                    hook_config.id, hook_config.priority
                )));
            }
        }

        Ok(())
    }

    /// Registers hooks from a configuration into a registry
    pub fn register_hooks(registry: &mut HookRegistry, config: &HooksConfigFile) -> Result<usize> {
        let mut registered_count = 0;

        for hook_config in &config.hooks {
            // Create a hook with no function (config-only hook)
            // The function can be set later by code if needed
            let hook = Hook::new(
                hook_config.id.clone(),
                hook_config.hook_type,
                hook_config.name.clone(),
                Box::new(|_ctx| Ok(HookResponse::continue_())),
            )
            .with_description(
                hook_config
                    .description.as_deref()
                    .unwrap_or(""),
            )
            .with_priority(hook_config.priority)
            .with_enabled(hook_config.enabled);

            registry.register(hook)?;
            registered_count += 1;
        }

        Ok(registered_count)
    }

    /// Registers hooks from multiple configurations
    pub fn register_hooks_from_multiple(
        registry: &mut HookRegistry,
        configs: &[HooksConfigFile],
    ) -> Result<usize> {
        let mut total_registered = 0;

        for config in configs {
            total_registered += Self::register_hooks(registry, config)?;
        }

        Ok(total_registered)
    }
}

impl Default for HookConfigurationManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Hook execution engine - runs hooks and manages execution flow
pub struct HookExecutionEngine<'a> {
    registry: &'a HookRegistry,
}

impl<'a> HookExecutionEngine<'a> {
    /// Creates a new hook execution engine
    pub fn new(registry: &'a HookRegistry) -> Self {
        Self { registry }
    }

    /// Executes all hooks of a specific type
    pub fn execute_hooks(
        &self,
        hook_type: HookType,
        session_id: String,
        project: String,
        data: impl Serialize,
    ) -> Result<HooksExecutionSummary> {
        let context = HookContext::new(hook_type, session_id, project, data)?;
        self.execute_hooks_with_context(context)
    }

    /// Executes all hooks of a specific type with a custom context
    pub fn execute_hooks_with_context(
        &self,
        context: HookContext,
    ) -> Result<HooksExecutionSummary> {
        let start_time = std::time::Instant::now();
        let hook_type = context.hook_type;

        // Get hooks for this type (already sorted by priority)
        let hooks = self.registry.get_by_type(hook_type);

        let mut hook_results = Vec::new();
        let mut executed_count = 0;
        let mut skipped_count = 0;
        let mut failed_count = 0;
        let mut final_response: Option<HookResponse> = None;

        // Execute each hook in sequence
        for hook in hooks {
            let hook_start = std::time::Instant::now();
            let hook_id = hook.id.clone();
            let hook_name = hook.name.clone();

            // Skip disabled hooks
            if !hook.enabled {
                hook_results.push(HookExecutionResult {
                    hook_id,
                    hook_name,
                    skipped: true,
                    response: None,
                    error: None,
                    execution_time_ms: 0,
                });
                skipped_count += 1;
                continue;
            }

            // Execute the hook
            let result = hook.execute(context.clone());

            let execution_time = hook_start.elapsed().as_millis() as u64;

            match result {
                Ok(response) => {
                    // Check if response halts execution
                    if response.should_halt() {
                        hook_results.push(HookExecutionResult {
                            hook_id,
                            hook_name,
                            skipped: false,
                            response: Some(response.clone()),
                            error: None,
                            execution_time_ms: execution_time,
                        });
                        executed_count += 1;
                        final_response = Some(response);
                        break; // Stop execution
                    }

                    // Continue with next hook
                    hook_results.push(HookExecutionResult {
                        hook_id,
                        hook_name,
                        skipped: false,
                        response: Some(response),
                        error: None,
                        execution_time_ms: execution_time,
                    });
                    executed_count += 1;
                }
                Err(err) => {
                    hook_results.push(HookExecutionResult {
                        hook_id,
                        hook_name,
                        skipped: false,
                        response: None,
                        error: Some(err.to_string()),
                        execution_time_ms: execution_time,
                    });
                    failed_count += 1;
                    // Continue with next hook even if this one failed
                }
            }
        }

        let total_time = start_time.elapsed().as_millis() as u64;

        Ok(HooksExecutionSummary {
            hook_type,
            executed_count,
            skipped_count,
            failed_count,
            final_response,
            hook_results,
            total_time_ms: total_time,
        })
    }

    /// Executes hooks and returns whether execution should continue
    pub fn should_continue(
        &self,
        hook_type: HookType,
        session_id: String,
        project: String,
        data: impl Serialize,
    ) -> Result<bool> {
        let summary = self.execute_hooks(hook_type, session_id, project, data)?;

        // If any hook halted, don't continue
        if summary.final_response.is_some() {
            return Ok(false);
        }

        // Continue if no hook halted execution
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hook_type_event_names() {
        assert_eq!(HookType::BeforeContext.event_name(), "before-context");
        assert_eq!(HookType::AfterContext.event_name(), "after-context");
        assert_eq!(HookType::BeforeInject.event_name(), "before-inject");
        assert_eq!(HookType::AfterInject.event_name(), "after-inject");
        assert_eq!(HookType::OnError.event_name(), "on-error");
    }

    #[test]
    fn test_hook_response_continue() {
        let response = HookResponse::continue_();
        assert!(response.should_continue());
        assert!(!response.should_halt());
    }

    #[test]
    fn test_hook_response_halt() {
        let response = HookResponse::halt("Test error");
        assert!(!response.should_continue());
        assert!(response.should_halt());
    }

    #[test]
    fn test_hook_response_modified() {
        let data = serde_json::json!({"key": "value"});
        let response = HookResponse::Modified { data };
        assert!(response.should_continue());
        assert!(!response.should_halt());
    }

    #[test]
    fn test_hook_context_new() {
        let context = HookContext::new(
            HookType::BeforeContext,
            "session-123".to_string(),
            "test-project".to_string(),
            serde_json::json!({"test": "data"}),
        )
        .unwrap();

        assert_eq!(context.hook_type, HookType::BeforeContext);
        assert_eq!(context.session_id, "session-123");
        assert_eq!(context.project, "test-project");
        assert!(context.error.is_none());
    }

    #[test]
    fn test_hook_context_with_error() {
        let context = HookContext::with_error(
            HookType::OnError,
            "session-123".to_string(),
            "test-project".to_string(),
            "Test error message",
        );

        assert_eq!(context.hook_type, HookType::OnError);
        assert_eq!(context.error, Some("Test error message".to_string()));
    }

    #[test]
    fn test_hook_registry() {
        let mut registry = HookRegistry::new();

        // Create a simple hook
        let hook = Hook::new(
            "hook-1".to_string(),
            HookType::BeforeContext,
            "Test Hook".to_string(),
            Box::new(|_ctx| Ok(HookResponse::continue_())),
        );

        registry.register(hook).unwrap();

        // Verify hook is registered
        assert!(registry.get("hook-1").is_some());
        assert_eq!(registry.list(), vec!["hook-1".to_string()]);

        // Get hooks by type
        let hooks = registry.get_by_type(HookType::BeforeContext);
        assert_eq!(hooks.len(), 1);

        // Unregister hook
        registry.unregister("hook-1").unwrap();
        assert!(registry.get("hook-1").is_none());
    }

    #[test]
    fn test_hook_priority_ordering() {
        let mut registry = HookRegistry::new();

        // Register hooks with different priorities
        registry
            .register(
                Hook::new(
                    "hook-1".to_string(),
                    HookType::BeforeContext,
                    "Low Priority".to_string(),
                    Box::new(|_ctx| Ok(HookResponse::continue_())),
                )
                .with_priority(1),
            )
            .unwrap();

        registry
            .register(
                Hook::new(
                    "hook-2".to_string(),
                    HookType::BeforeContext,
                    "High Priority".to_string(),
                    Box::new(|_ctx| Ok(HookResponse::continue_())),
                )
                .with_priority(10),
            )
            .unwrap();

        let hooks = registry.get_by_type(HookType::BeforeContext);
        assert_eq!(hooks.len(), 2);
        assert_eq!(hooks[0].name, "High Priority"); // Higher priority first
        assert_eq!(hooks[1].name, "Low Priority");
    }

    #[test]
    fn test_hook_execution() {
        let hook = Hook::new(
            "hook-1".to_string(),
            HookType::BeforeContext,
            "Test Hook".to_string(),
            Box::new(|ctx| {
                assert_eq!(ctx.session_id, "session-123");
                Ok(HookResponse::halt("Test halt"))
            }),
        );

        let context = HookContext::new(
            HookType::BeforeContext,
            "session-123".to_string(),
            "test-project".to_string(),
            serde_json::json!({}),
        )
        .unwrap();

        let response = hook.execute(context).unwrap();
        assert!(response.should_halt());
    }

    #[test]
    fn test_disabled_hook() {
        let hook = Hook::new(
            "hook-1".to_string(),
            HookType::BeforeContext,
            "Test Hook".to_string(),
            Box::new(|_ctx| Ok(HookResponse::halt("Should not run"))),
        )
        .with_enabled(false);

        let context = HookContext::new(
            HookType::BeforeContext,
            "session-123".to_string(),
            "test-project".to_string(),
            serde_json::json!({}),
        )
        .unwrap();

        let response = hook.execute(context).unwrap();
        assert!(response.should_continue()); // Disabled hooks continue
    }

    #[test]
    fn test_execution_engine_empty_hooks() {
        let registry = HookRegistry::new();
        let engine = HookExecutionEngine::new(&registry);

        let summary = engine
            .execute_hooks(
                HookType::BeforeContext,
                "session-123".to_string(),
                "test-project".to_string(),
                serde_json::json!({}),
            )
            .unwrap();

        assert_eq!(summary.executed_count, 0);
        assert_eq!(summary.skipped_count, 0);
        assert_eq!(summary.failed_count, 0);
        assert!(summary.final_response.is_none());
        assert_eq!(summary.hook_results.len(), 0);
    }

    #[test]
    fn test_execution_engine_single_hook() {
        let mut registry = HookRegistry::new();

        registry
            .register(Hook::new(
                "hook-1".to_string(),
                HookType::BeforeContext,
                "Test Hook".to_string(),
                Box::new(|_ctx| Ok(HookResponse::continue_())),
            ))
            .unwrap();

        let engine = HookExecutionEngine::new(&registry);

        let summary = engine
            .execute_hooks(
                HookType::BeforeContext,
                "session-123".to_string(),
                "test-project".to_string(),
                serde_json::json!({"key": "value"}),
            )
            .unwrap();

        assert_eq!(summary.executed_count, 1);
        assert_eq!(summary.skipped_count, 0);
        assert_eq!(summary.failed_count, 0);
        assert!(summary.final_response.is_none());
        assert_eq!(summary.hook_results.len(), 1);
        assert!(!summary.hook_results[0].skipped);
        assert!(summary.hook_results[0].response.is_some());
    }

    #[test]
    fn test_execution_engine_multiple_hooks_priority_order() {
        let mut registry = HookRegistry::new();

        registry
            .register(
                Hook::new(
                    "hook-1".to_string(),
                    HookType::BeforeContext,
                    "Low Priority".to_string(),
                    Box::new(|_ctx| Ok(HookResponse::continue_())),
                )
                .with_priority(1),
            )
            .unwrap();

        registry
            .register(
                Hook::new(
                    "hook-2".to_string(),
                    HookType::BeforeContext,
                    "High Priority".to_string(),
                    Box::new(|_ctx| Ok(HookResponse::continue_())),
                )
                .with_priority(10),
            )
            .unwrap();

        registry
            .register(
                Hook::new(
                    "hook-3".to_string(),
                    HookType::BeforeContext,
                    "Medium Priority".to_string(),
                    Box::new(|_ctx| Ok(HookResponse::continue_())),
                )
                .with_priority(5),
            )
            .unwrap();

        let engine = HookExecutionEngine::new(&registry);

        let summary = engine
            .execute_hooks(
                HookType::BeforeContext,
                "session-123".to_string(),
                "test-project".to_string(),
                serde_json::json!({}),
            )
            .unwrap();

        assert_eq!(summary.executed_count, 3);
        assert_eq!(summary.hook_results[0].hook_name, "High Priority");
        assert_eq!(summary.hook_results[1].hook_name, "Medium Priority");
        assert_eq!(summary.hook_results[2].hook_name, "Low Priority");
    }

    #[test]
    fn test_execution_engine_halt_response() {
        let mut registry = HookRegistry::new();

        // Higher priority runs first
        registry
            .register(
                Hook::new(
                    "hook-1".to_string(),
                    HookType::BeforeContext,
                    "Continue Hook".to_string(),
                    Box::new(|_ctx| Ok(HookResponse::continue_())),
                )
                .with_priority(10),
            )
            .unwrap();

        registry
            .register(
                Hook::new(
                    "hook-2".to_string(),
                    HookType::BeforeContext,
                    "Halt Hook".to_string(),
                    Box::new(|_ctx| Ok(HookResponse::halt("Stopping execution"))),
                )
                .with_priority(5), // Lower priority, runs second
            )
            .unwrap();

        // This hook should not execute (lowest priority)
        registry
            .register(
                Hook::new(
                    "hook-3".to_string(),
                    HookType::BeforeContext,
                    "Should Not Run".to_string(),
                    Box::new(|_ctx| Ok(HookResponse::continue_())),
                )
                .with_priority(1),
            )
            .unwrap();

        let engine = HookExecutionEngine::new(&registry);

        let summary = engine
            .execute_hooks(
                HookType::BeforeContext,
                "session-123".to_string(),
                "test-project".to_string(),
                serde_json::json!({}),
            )
            .unwrap();

        assert_eq!(summary.executed_count, 2); // hook-1 (priority 10) and hook-2 (priority 5)
        assert!(summary.final_response.is_some());
        assert!(summary.final_response.unwrap().should_halt());
    }

    #[test]
    fn test_execution_engine_disabled_hooks_skipped() {
        let mut registry = HookRegistry::new();

        registry
            .register(
                Hook::new(
                    "hook-1".to_string(),
                    HookType::BeforeContext,
                    "Enabled Hook".to_string(),
                    Box::new(|_ctx| Ok(HookResponse::continue_())),
                )
                .with_enabled(true)
                .with_priority(10),
            )
            .unwrap();

        registry
            .register(
                Hook::new(
                    "hook-2".to_string(),
                    HookType::BeforeContext,
                    "Disabled Hook".to_string(),
                    Box::new(|_ctx| Ok(HookResponse::continue_())),
                )
                .with_enabled(false)
                .with_priority(5),
            )
            .unwrap();

        let engine = HookExecutionEngine::new(&registry);

        let summary = engine
            .execute_hooks(
                HookType::BeforeContext,
                "session-123".to_string(),
                "test-project".to_string(),
                serde_json::json!({}),
            )
            .unwrap();

        assert_eq!(summary.executed_count, 1);
        assert_eq!(summary.skipped_count, 1);
        // hook-1 (priority 10) runs first and is enabled
        assert_eq!(summary.hook_results[0].hook_name, "Enabled Hook");
        assert!(summary.hook_results[0].skipped == false);
        // hook-2 (priority 5) runs second and is disabled
        assert_eq!(summary.hook_results[1].hook_name, "Disabled Hook");
        assert!(summary.hook_results[1].skipped == true);
    }

    #[test]
    fn test_execution_engine_hook_error() {
        let mut registry = HookRegistry::new();

        registry
            .register(
                Hook::new(
                    "hook-1".to_string(),
                    HookType::BeforeContext,
                    "Error Hook".to_string(),
                    Box::new(|_ctx| Err(HookError::ExecutionFailed("Hook failed".to_string()))),
                )
                .with_priority(10),
            )
            .unwrap();

        registry
            .register(
                Hook::new(
                    "hook-2".to_string(),
                    HookType::BeforeContext,
                    "Continue Hook".to_string(),
                    Box::new(|_ctx| Ok(HookResponse::continue_())),
                )
                .with_priority(5),
            )
            .unwrap();

        let engine = HookExecutionEngine::new(&registry);

        let summary = engine
            .execute_hooks(
                HookType::BeforeContext,
                "session-123".to_string(),
                "test-project".to_string(),
                serde_json::json!({}),
            )
            .unwrap();

        assert_eq!(summary.executed_count, 1);
        assert_eq!(summary.failed_count, 1);
        assert!(summary.hook_results[0].error.is_some());
        assert!(summary.hook_results[1].error.is_none());
    }

    #[test]
    fn test_execution_engine_should_continue() {
        let mut registry = HookRegistry::new();

        registry
            .register(Hook::new(
                "hook-1".to_string(),
                HookType::BeforeContext,
                "Continue Hook".to_string(),
                Box::new(|_ctx| Ok(HookResponse::continue_())),
            ))
            .unwrap();

        let engine = HookExecutionEngine::new(&registry);

        let should_continue = engine
            .should_continue(
                HookType::BeforeContext,
                "session-123".to_string(),
                "test-project".to_string(),
                serde_json::json!({}),
            )
            .unwrap();

        assert!(should_continue);
    }

    #[test]
    fn test_execution_engine_should_not_continue() {
        let mut registry = HookRegistry::new();

        registry
            .register(Hook::new(
                "hook-1".to_string(),
                HookType::BeforeContext,
                "Halt Hook".to_string(),
                Box::new(|_ctx| Ok(HookResponse::halt("Stop"))),
            ))
            .unwrap();

        let engine = HookExecutionEngine::new(&registry);

        let should_continue = engine
            .should_continue(
                HookType::BeforeContext,
                "session-123".to_string(),
                "test-project".to_string(),
                serde_json::json!({}),
            )
            .unwrap();

        assert!(!should_continue);
    }

    #[test]
    fn test_execution_engine_modified_response() {
        let mut registry = HookRegistry::new();

        registry
            .register(Hook::new(
                "hook-1".to_string(),
                HookType::BeforeContext,
                "Modify Hook".to_string(),
                Box::new(|_ctx| HookResponse::modified(serde_json::json!({"modified": true}))),
            ))
            .unwrap();

        let engine = HookExecutionEngine::new(&registry);

        let summary = engine
            .execute_hooks(
                HookType::BeforeContext,
                "session-123".to_string(),
                "test-project".to_string(),
                serde_json::json!({"original": true}),
            )
            .unwrap();

        assert_eq!(summary.executed_count, 1);
        assert!(summary.hook_results[0].response.is_some());

        if let Some(HookResponse::Modified { data }) = &summary.hook_results[0].response {
            assert_eq!(data.get("modified"), Some(&serde_json::Value::Bool(true)));
        } else {
            panic!("Expected Modified response");
        }
    }

    #[test]
    fn test_hook_config_valid() {
        let config_toml = r#"
            [[hooks]]
            id = "test-hook-1"
            type = "before-context"
            name = "Test Hook 1"
            description = "A test hook"
            priority = 100
            enabled = true

            [[hooks]]
            id = "test-hook-2"
            type = "after-context"
            name = "Test Hook 2"
            priority = 50
            enabled = false
        "#;

        let config: HooksConfigFile = toml::from_str(config_toml).unwrap();
        assert_eq!(config.hooks.len(), 2);
        assert_eq!(config.hooks[0].id, "test-hook-1");
        assert_eq!(config.hooks[0].hook_type, HookType::BeforeContext);
        assert_eq!(config.hooks[0].name, "Test Hook 1");
        assert_eq!(config.hooks[0].priority, 100);
        assert!(config.hooks[0].enabled);
        assert_eq!(config.hooks[1].priority, 50);
        assert!(!config.hooks[1].enabled);
    }

    #[test]
    fn test_hook_config_defaults() {
        let config_toml = r#"
            [[hooks]]
            id = "test-hook"
            type = "before-context"
            name = "Test Hook"
        "#;

        let config: HooksConfigFile = toml::from_str(config_toml).unwrap();
        assert_eq!(config.hooks[0].priority, 0); // default_priority
        assert!(config.hooks[0].enabled); // default_enabled
        assert!(config.hooks[0].description.is_none());
    }

    #[test]
    fn test_hook_config_validate_empty_id() {
        let config = HooksConfigFile {
            hooks: vec![HookConfig {
                id: "".to_string(),
                hook_type: HookType::BeforeContext,
                name: "Test Hook".to_string(),
                description: None,
                priority: 0,
                enabled: true,
            }],
        };

        let result = HookConfigurationManager::validate_config(&config);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("empty ID"));
    }

    #[test]
    fn test_hook_config_validate_empty_name() {
        let config = HooksConfigFile {
            hooks: vec![HookConfig {
                id: "test-hook".to_string(),
                hook_type: HookType::BeforeContext,
                name: "".to_string(),
                description: None,
                priority: 0,
                enabled: true,
            }],
        };

        let result = HookConfigurationManager::validate_config(&config);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("empty name"));
    }

    #[test]
    fn test_hook_config_validate_duplicate_id() {
        let config = HooksConfigFile {
            hooks: vec![
                HookConfig {
                    id: "duplicate-id".to_string(),
                    hook_type: HookType::BeforeContext,
                    name: "Hook 1".to_string(),
                    description: None,
                    priority: 0,
                    enabled: true,
                },
                HookConfig {
                    id: "duplicate-id".to_string(),
                    hook_type: HookType::AfterContext,
                    name: "Hook 2".to_string(),
                    description: None,
                    priority: 0,
                    enabled: true,
                },
            ],
        };

        let result = HookConfigurationManager::validate_config(&config);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Duplicate hook ID"));
    }

    #[test]
    fn test_hook_config_validate_priority_out_of_range() {
        let config = HooksConfigFile {
            hooks: vec![HookConfig {
                id: "test-hook".to_string(),
                hook_type: HookType::BeforeContext,
                name: "Test Hook".to_string(),
                description: None,
                priority: 2000, // Out of range [-1000, 1000]
                enabled: true,
            }],
        };

        let result = HookConfigurationManager::validate_config(&config);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("priority out of range"));
    }

    #[test]
    fn test_hook_config_validate_valid() {
        let config = HooksConfigFile {
            hooks: vec![
                HookConfig {
                    id: "hook-1".to_string(),
                    hook_type: HookType::BeforeContext,
                    name: "Hook 1".to_string(),
                    description: Some("Description".to_string()),
                    priority: 100,
                    enabled: true,
                },
                HookConfig {
                    id: "hook-2".to_string(),
                    hook_type: HookType::AfterContext,
                    name: "Hook 2".to_string(),
                    description: None,
                    priority: -500,
                    enabled: false,
                },
            ],
        };

        let result = HookConfigurationManager::validate_config(&config);
        assert!(result.is_ok());
    }

    #[test]
    fn test_hook_config_manager_register_hooks() {
        let config = HooksConfigFile {
            hooks: vec![
                HookConfig {
                    id: "hook-1".to_string(),
                    hook_type: HookType::BeforeContext,
                    name: "Hook 1".to_string(),
                    description: Some("First hook".to_string()),
                    priority: 100,
                    enabled: true,
                },
                HookConfig {
                    id: "hook-2".to_string(),
                    hook_type: HookType::AfterContext,
                    name: "Hook 2".to_string(),
                    description: None,
                    priority: 50,
                    enabled: false,
                },
            ],
        };

        let mut registry = HookRegistry::new();
        let count = HookConfigurationManager::register_hooks(&mut registry, &config).unwrap();

        assert_eq!(count, 2);

        // Verify hooks are registered
        assert!(registry.get("hook-1").is_some());
        assert!(registry.get("hook-2").is_some());

        // Verify hook properties
        let hook1 = registry.get("hook-1").unwrap();
        assert_eq!(hook1.name, "Hook 1");
        assert_eq!(hook1.hook_type, HookType::BeforeContext);
        assert_eq!(hook1.priority, 100);
        assert!(hook1.enabled);
        assert_eq!(hook1.description, Some("First hook".to_string()));

        let hook2 = registry.get("hook-2").unwrap();
        assert_eq!(hook2.name, "Hook 2");
        assert_eq!(hook2.hook_type, HookType::AfterContext);
        assert!(!hook2.enabled);
    }

    #[test]
    fn test_hook_config_manager_load_from_file() {
        use std::io::Write;
        use tempfile::NamedTempFile;

        let config_toml = r#"
            [[hooks]]
            id = "file-hook-1"
            type = "before-context"
            name = "File Hook 1"
            priority = 100

            [[hooks]]
            id = "file-hook-2"
            type = "after-context"
            name = "File Hook 2"
            priority = 50
        "#;

        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(config_toml.as_bytes()).unwrap();
        temp_file.flush().unwrap();

        let config = HookConfigurationManager::load_from_file(temp_file.path()).unwrap();
        assert_eq!(config.hooks.len(), 2);
        assert_eq!(config.hooks[0].id, "file-hook-1");
        assert_eq!(config.hooks[1].id, "file-hook-2");
    }

    #[test]
    fn test_hook_config_manager_load_from_file_invalid_toml() {
        use std::io::Write;
        use tempfile::NamedTempFile;

        let invalid_toml = r#"
            [[hooks]
            id = "missing-bracket"
            type = "before-context"
        "#;

        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(invalid_toml.as_bytes()).unwrap();
        temp_file.flush().unwrap();

        let result = HookConfigurationManager::load_from_file(temp_file.path());
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Failed to parse TOML"));
    }

    #[test]
    fn test_hook_config_manager_load_from_file_not_found() {
        let result = HookConfigurationManager::load_from_file("/nonexistent/file.toml");
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Failed to read file"));
    }

    #[test]
    fn test_hook_config_manager_register_multiple_configs() {
        let config1 = HooksConfigFile {
            hooks: vec![HookConfig {
                id: "hook-1".to_string(),
                hook_type: HookType::BeforeContext,
                name: "Hook 1".to_string(),
                description: None,
                priority: 0,
                enabled: true,
            }],
        };

        let config2 = HooksConfigFile {
            hooks: vec![
                HookConfig {
                    id: "hook-2".to_string(),
                    hook_type: HookType::AfterContext,
                    name: "Hook 2".to_string(),
                    description: None,
                    priority: 0,
                    enabled: true,
                },
                HookConfig {
                    id: "hook-3".to_string(),
                    hook_type: HookType::BeforeInject,
                    name: "Hook 3".to_string(),
                    description: None,
                    priority: 0,
                    enabled: true,
                },
            ],
        };

        let mut registry = HookRegistry::new();
        let count = HookConfigurationManager::register_hooks_from_multiple(
            &mut registry,
            &[config1, config2],
        )
        .unwrap();

        assert_eq!(count, 3);
        assert!(registry.get("hook-1").is_some());
        assert!(registry.get("hook-2").is_some());
        assert!(registry.get("hook-3").is_some());
    }

    #[test]
    fn test_hook_config_manager_load_from_directory() {
        use tempfile::TempDir;

        let temp_dir = TempDir::new().unwrap();

        // Create first config file
        let config1_path = temp_dir.path().join("config1.toml");
        let config1_toml = r#"
            [[hooks]]
            id = "dir-hook-1"
            type = "before-context"
            name = "Dir Hook 1"
        "#;
        fs::write(&config1_path, config1_toml).unwrap();

        // Create second config file
        let config2_path = temp_dir.path().join("config2.toml");
        let config2_toml = r#"
            [[hooks]]
            id = "dir-hook-2"
            type = "after-context"
            name = "Dir Hook 2"
        "#;
        fs::write(&config2_path, config2_toml).unwrap();

        // Create a non-TOML file (should be ignored)
        let readme_path = temp_dir.path().join("README.md");
        fs::write(&readme_path, "This is not a config file").unwrap();

        let configs = HookConfigurationManager::load_from_directory(temp_dir.path()).unwrap();
        assert_eq!(configs.len(), 2);

        // Collect all hook IDs from configs (order may vary)
        let hook_ids: Vec<&str> = configs
            .iter()
            .flat_map(|config| config.hooks.iter().map(|h| h.id.as_str()))
            .collect();

        assert!(hook_ids.contains(&"dir-hook-1"));
        assert!(hook_ids.contains(&"dir-hook-2"));
        assert_eq!(hook_ids.len(), 2);
    }

    #[test]
    fn test_hook_config_manager_load_from_directory_not_found() {
        let result = HookConfigurationManager::load_from_directory("/nonexistent/directory");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("does not exist"));
    }

    #[test]
    fn test_hook_config_manager_load_from_directory_not_a_directory() {
        use std::io::Write;
        use tempfile::NamedTempFile;

        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"not a directory").unwrap();
        temp_file.flush().unwrap();

        let result = HookConfigurationManager::load_from_directory(temp_file.path());
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("not a directory"));
    }

    #[test]
    fn test_hook_config_preserves_priority_ordering() {
        let config = HooksConfigFile {
            hooks: vec![
                HookConfig {
                    id: "low-priority".to_string(),
                    hook_type: HookType::BeforeContext,
                    name: "Low Priority".to_string(),
                    description: None,
                    priority: 1,
                    enabled: true,
                },
                HookConfig {
                    id: "high-priority".to_string(),
                    hook_type: HookType::BeforeContext,
                    name: "High Priority".to_string(),
                    description: None,
                    priority: 100,
                    enabled: true,
                },
                HookConfig {
                    id: "medium-priority".to_string(),
                    hook_type: HookType::BeforeContext,
                    name: "Medium Priority".to_string(),
                    description: None,
                    priority: 50,
                    enabled: true,
                },
            ],
        };

        let mut registry = HookRegistry::new();
        HookConfigurationManager::register_hooks(&mut registry, &config).unwrap();

        let hooks = registry.get_by_type(HookType::BeforeContext);
        assert_eq!(hooks.len(), 3);
        assert_eq!(hooks[0].id, "high-priority");
        assert_eq!(hooks[1].id, "medium-priority");
        assert_eq!(hooks[2].id, "low-priority");
    }
}
