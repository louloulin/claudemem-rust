//! Hook system for context building lifecycle events
//!
//! Hooks allow external code to intercept and modify behavior at specific points
//! during the context building process. Inspired by Claude Code's hook system.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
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
pub enum HookResponse {
    /// Continue with normal execution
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

impl Default for HookResponse {
    fn default() -> Self {
        Self::Continue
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
        self.data.get(key).and_then(|v| serde_json::from_value(v.clone()).ok())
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
    pub fn new(
        id: String,
        hook_type: HookType,
        name: String,
        function: HookFunction,
    ) -> Self {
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
            .register(Hook::new(
                "hook-1".to_string(),
                HookType::BeforeContext,
                "Low Priority".to_string(),
                Box::new(|_ctx| Ok(HookResponse::continue_())),
            )
            .with_priority(1))
            .unwrap();

        registry
            .register(Hook::new(
                "hook-2".to_string(),
                HookType::BeforeContext,
                "High Priority".to_string(),
                Box::new(|_ctx| Ok(HookResponse::continue_())),
            )
            .with_priority(10))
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
            .register(Hook::new(
                "hook-1".to_string(),
                HookType::BeforeContext,
                "Low Priority".to_string(),
                Box::new(|_ctx| Ok(HookResponse::continue_())),
            )
            .with_priority(1))
            .unwrap();

        registry
            .register(Hook::new(
                "hook-2".to_string(),
                HookType::BeforeContext,
                "High Priority".to_string(),
                Box::new(|_ctx| Ok(HookResponse::continue_())),
            )
            .with_priority(10))
            .unwrap();

        registry
            .register(Hook::new(
                "hook-3".to_string(),
                HookType::BeforeContext,
                "Medium Priority".to_string(),
                Box::new(|_ctx| Ok(HookResponse::continue_())),
            )
            .with_priority(5))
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
                    Box::new(|_ctx| {
                        Err(HookError::ExecutionFailed("Hook failed".to_string()))
                    }),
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
                Box::new(|_ctx| {
                    HookResponse::modified(serde_json::json!({"modified": true}))
                }),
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
}
