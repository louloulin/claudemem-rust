//! CLI Handlers for user commands
//!
//! Handlers provide the main user-facing command interface, integrating
//! CLI adapters with the core session/observation system and hook lifecycle.

use crate::{
    adapters::Adapter,
    event::{Event, EventBus, Topic},
    hooks::{HookExecutionEngine, HookRegistry, HookResponse, HookType},
    observation::{Observation, ObservationType},
    session::Session,
};
use chrono::Utc;
use std::sync::Arc;

/// Handler execution result
pub type HandlerResult<T> = Result<T, HandlerError>;

/// Handler errors
#[derive(Debug, thiserror::Error)]
pub enum HandlerError {
    #[error("Adapter error: {0}")]
    AdapterError(#[from] crate::adapters::AdapterError),

    #[error("Hook error: {0}")]
    HookError(#[from] crate::hooks::HookError),

    #[error("Event error: {0}")]
    EventError(#[from] crate::event::EventError),

    #[error("Session not found: {0}")]
    SessionNotFound(String),

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("Handler failed: {0}")]
    HandlerFailed(String),
}

/// Handler trait for extensibility
pub trait Handler: Send + Sync {
    /// Handle input and return result
    fn handle(&self, input: &str, session: &Session) -> HandlerResult<HandlerOutput>;

    /// Get handler name
    fn name(&self) -> &str {
        std::any::type_name::<Self>()
    }

    /// Get handler description
    fn description(&self) -> &str {
        "Default handler description"
    }
}

/// Output from handler execution
#[derive(Debug, Clone)]
pub struct HandlerOutput {
    /// Data to return to caller
    pub data: String,
    /// Modified session (if any)
    pub session: Option<Session>,
    /// Observations created
    pub observations: Vec<Observation>,
    /// Whether to continue processing
    pub continue_processing: bool,
}

impl HandlerOutput {
    /// Create a new handler output
    pub fn new(data: String) -> Self {
        Self {
            data,
            session: None,
            observations: Vec::new(),
            continue_processing: true,
        }
    }

    /// Add session to output
    pub fn with_session(mut self, session: Session) -> Self {
        self.session = Some(session);
        self
    }

    /// Add observations to output
    pub fn with_observations(mut self, observations: Vec<Observation>) -> Self {
        self.observations = observations;
        self
    }

    /// Set continue processing flag
    pub fn with_continue(mut self, continue_processing: bool) -> Self {
        self.continue_processing = continue_processing;
        self
    }
}

/// User Message Handler - adds user messages to sessions
pub struct UserMessageHandler {
    /// Adapter for parsing input
    adapter: Arc<dyn Adapter>,
    /// Hook registry for lifecycle events
    hooks: Arc<HookRegistry>,
    /// Event bus for publishing events
    event_bus: Arc<EventBus>,
}

impl UserMessageHandler {
    /// Create a new user message handler
    pub fn new(
        adapter: Arc<dyn Adapter>,
        hooks: Arc<HookRegistry>,
        event_bus: Arc<EventBus>,
    ) -> Self {
        Self {
            adapter,
            hooks,
            event_bus,
        }
    }

    /// Process user message through hooks
    fn process_with_hooks(&self, session: &Session, content: &str) -> Result<String, HandlerError> {
        let engine = HookExecutionEngine::new(&self.hooks);

        // Execute BeforeContext hooks
        let summary = engine.execute_hooks(
            HookType::BeforeContext,
            session.id.clone(),
            session.project.clone(),
            serde_json::json!({ "content": content }),
        )?;

        // Check if any hook halted execution
        if let Some(HookResponse::Halt { reason }) = summary.final_response {
            return Err(HandlerError::HandlerFailed(format!(
                "Execution halted by hook: {}",
                reason
            )));
        }

        // Process any modified data from hooks
        let processed_content =
            if let Some(HookResponse::Modified { data }) = summary.final_response {
                data.get("content")
                    .and_then(|v| v.as_str())
                    .unwrap_or(content)
                    .to_string()
            } else {
                content.to_string()
            };

        // Execute AfterContext hooks
        engine.execute_hooks(
            HookType::AfterContext,
            session.id.clone(),
            session.project.clone(),
            serde_json::json!({ "content": processed_content }),
        )?;

        Ok(processed_content)
    }
}

impl Handler for UserMessageHandler {
    fn handle(&self, input: &str, session: &Session) -> HandlerResult<HandlerOutput> {
        // Parse input using adapter
        let observations = self.adapter.parse(input, &session.id)?;

        if observations.is_empty() {
            return Ok(HandlerOutput::new("No observations created".to_string()));
        }

        // Process through hooks
        let processed_content = self.process_with_hooks(session, input)?;

        // Create observation from processed content
        let observation = Observation::new(
            session.id.clone(),
            ObservationType::UserMessage,
            processed_content,
        )
        .with_metadata("handler", "user_message")
        .with_metadata("timestamp", Utc::now().to_rfc3339());

        // Publish event
        let event = Event::new(Topic::new("observation.created"), &observation)?;

        let _ = self.event_bus.publish(event);

        Ok(
            HandlerOutput::new(format!("Created {} observation(s)", observations.len() + 1))
                .with_observations(vec![observation]),
        )
    }

    fn name(&self) -> &str {
        "UserMessageHandler"
    }

    fn description(&self) -> &str {
        "Handles user messages, parses them with adapters, and stores observations"
    }
}

/// Context Builder Handler - builds context for LLM consumption
pub struct ContextBuilderHandler {
    /// Hook registry for lifecycle events
    hooks: Arc<HookRegistry>,
    /// Event bus for publishing events
    /// Reserved for future event publishing functionality
    #[expect(dead_code, reason = "Reserved for v0.2.0 event publishing")]
    event_bus: Arc<EventBus>,
}

impl ContextBuilderHandler {
    /// Create a new context builder handler
    pub fn new(hooks: Arc<HookRegistry>, event_bus: Arc<EventBus>) -> Self {
        Self { hooks, event_bus }
    }

    /// Build context from observations
    fn build_context(&self, observations: &[Observation]) -> String {
        if observations.is_empty() {
            return String::new();
        }

        let mut context = String::from("## Context\n\n");

        for obs in observations {
            context.push_str(&format!(
                "### {} @ {}\n{}\n\n",
                obs.observation_type,
                obs.timestamp.format("%Y-%m-%d %H:%M:%S"),
                obs.content
            ));
        }

        context
    }
}

impl Handler for ContextBuilderHandler {
    fn handle(&self, _input: &str, session: &Session) -> HandlerResult<HandlerOutput> {
        let engine = HookExecutionEngine::new(&self.hooks);

        // Execute BeforeInject hooks
        let summary = engine.execute_hooks(
            HookType::BeforeInject,
            session.id.clone(),
            session.project.clone(),
            serde_json::json!({ "session_id": session.id }),
        )?;

        // Check if any hook halted execution
        if let Some(HookResponse::Halt { reason }) = summary.final_response {
            return Err(HandlerError::HandlerFailed(format!(
                "Context building halted: {}",
                reason
            )));
        }

        // Build context (placeholder - would fetch observations from storage)
        let context_text = self.build_context(&[]);

        // Execute AfterInject hooks
        engine.execute_hooks(
            HookType::AfterInject,
            session.id.clone(),
            session.project.clone(),
            serde_json::json!({ "context": context_text }),
        )?;

        Ok(HandlerOutput::new(context_text))
    }

    fn name(&self) -> &str {
        "ContextBuilderHandler"
    }

    fn description(&self) -> &str {
        "Builds context from observations for LLM consumption"
    }
}

/// Summarize Handler - generates summaries from observations
pub struct SummarizeHandler {
    /// Hook registry for lifecycle events
    hooks: Arc<HookRegistry>,
    /// Event bus for publishing events
    event_bus: Arc<EventBus>,
}

impl SummarizeHandler {
    /// Create a new summarize handler
    pub fn new(hooks: Arc<HookRegistry>, event_bus: Arc<EventBus>) -> Self {
        Self { hooks, event_bus }
    }
}

impl Handler for SummarizeHandler {
    fn handle(&self, input: &str, session: &Session) -> HandlerResult<HandlerOutput> {
        let engine = HookExecutionEngine::new(&self.hooks);

        // Execute hooks before summarization
        engine.execute_hooks(
            HookType::BeforeContext,
            session.id.clone(),
            session.project.clone(),
            serde_json::json!({ "input": input }),
        )?;

        // Generate summary (placeholder - would use actual summarization logic)
        let summary = format!("Summary for session {}: {}", session.id, input);

        // Execute hooks after summarization
        engine.execute_hooks(
            HookType::AfterContext,
            session.id.clone(),
            session.project.clone(),
            serde_json::json!({ "summary": summary }),
        )?;

        // Publish summary event
        let event = Event::new(
            Topic::new("summary.created"),
            serde_json::json!({ "summary": summary, "session_id": session.id }),
        )?;

        let _ = self.event_bus.publish(event);

        Ok(HandlerOutput::new(summary))
    }

    fn name(&self) -> &str {
        "SummarizeHandler"
    }

    fn description(&self) -> &str {
        "Generates summaries from session observations"
    }
}

/// Session Init Handler - initializes new sessions
pub struct SessionInitHandler {
    /// Hook registry for lifecycle events
    hooks: Arc<HookRegistry>,
    /// Event bus for publishing events
    event_bus: Arc<EventBus>,
}

impl SessionInitHandler {
    /// Create a new session init handler
    pub fn new(hooks: Arc<HookRegistry>, event_bus: Arc<EventBus>) -> Self {
        Self { hooks, event_bus }
    }
}

impl Handler for SessionInitHandler {
    fn handle(&self, input: &str, _session: &Session) -> HandlerResult<HandlerOutput> {
        let engine = HookExecutionEngine::new(&self.hooks);

        // Parse project from input (format: "project:prompt")
        let parts: Vec<&str> = input.splitn(2, ':').collect();
        let (project, prompt) = if parts.len() == 2 {
            (parts[0].to_string(), parts[1].to_string())
        } else {
            ("default".to_string(), input.to_string())
        };

        // Create new session
        let new_session = Session::new(project.clone(), prompt.clone());

        // Execute hooks with new session context
        engine.execute_hooks(
            HookType::BeforeContext,
            new_session.id.clone(),
            project,
            serde_json::json!({
                "user_prompt": prompt,
                "started_at": new_session.started_at.to_rfc3339(),
            }),
        )?;

        // Publish session created event
        let event = Event::new(Topic::new("session.created"), &new_session)?;

        let _ = self.event_bus.publish(event);

        let output = format!(
            "Session initialized: {}\nProject: {}\nPrompt: {}",
            new_session.id, new_session.project, new_session.user_prompt
        );

        Ok(HandlerOutput::new(output)
            .with_session(new_session)
            .with_continue(true))
    }

    fn name(&self) -> &str {
        "SessionInitHandler"
    }

    fn description(&self) -> &str {
        "Initializes new sessions with project and prompt"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::RawInputAdapter;
    use std::sync::Arc;

    fn create_test_components() -> (Arc<HookRegistry>, Arc<EventBus>) {
        let hooks = Arc::new(HookRegistry::new());
        let event_bus = Arc::new(EventBus::new());
        (hooks, event_bus)
    }

    fn create_test_session() -> Session {
        Session::new("test-project".to_string(), "Test prompt".to_string())
    }

    #[test]
    fn test_user_message_handler_basic() {
        let (hooks, event_bus) = create_test_components();
        let adapter = Arc::new(RawInputAdapter::new());
        let handler = UserMessageHandler::new(adapter, hooks, event_bus);
        let session = create_test_session();

        let result = handler.handle("Hello, world!", &session);
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output.observations.len(), 1);
        assert!(output.data.contains("observation"));
    }

    #[test]
    fn test_user_message_handler_empty_input() {
        let (hooks, event_bus) = create_test_components();
        let adapter = Arc::new(RawInputAdapter::new());
        let handler = UserMessageHandler::new(adapter, hooks, event_bus);
        let session = create_test_session();

        let result = handler.handle("   ", &session);
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output.observations.len(), 0);
        assert!(output.data.contains("No observations"));
    }

    #[test]
    fn test_context_builder_handler() {
        let (hooks, event_bus) = create_test_components();
        let handler = ContextBuilderHandler::new(hooks, event_bus);
        let session = create_test_session();

        let result = handler.handle("", &session);
        assert!(result.is_ok());

        let output = result.unwrap();
        // Context should be empty since we're not fetching observations
        assert_eq!(output.data, "");
    }

    #[test]
    fn test_summarize_handler() {
        let (hooks, event_bus) = create_test_components();
        let handler = SummarizeHandler::new(hooks, event_bus);
        let session = create_test_session();

        let result = handler.handle("Test summary request", &session);
        assert!(result.is_ok());

        let output = result.unwrap();
        assert!(output.data.contains("Summary"));
        assert!(output.data.contains(&session.id));
    }

    #[test]
    fn test_session_init_handler_with_project() {
        let (hooks, event_bus) = create_test_components();
        let handler = SessionInitHandler::new(hooks, event_bus);
        let session = create_test_session();

        let result = handler.handle("my-project:Build a feature", &session);
        assert!(result.is_ok());

        let output = result.unwrap();
        assert!(output.data.contains("Session initialized"));
        assert!(output.data.contains("my-project"));

        let new_session = output.session.expect("Session should be created");
        assert_eq!(new_session.project, "my-project");
        assert_eq!(new_session.user_prompt, "Build a feature");
    }

    #[test]
    fn test_session_init_handler_without_project() {
        let (hooks, event_bus) = create_test_components();
        let handler = SessionInitHandler::new(hooks, event_bus);
        let session = create_test_session();

        let result = handler.handle("Just a prompt", &session);
        assert!(result.is_ok());

        let output = result.unwrap();
        let new_session = output.session.expect("Session should be created");
        assert_eq!(new_session.project, "default");
        assert_eq!(new_session.user_prompt, "Just a prompt");
    }

    #[test]
    fn test_handler_output_builder() {
        let output = HandlerOutput::new("test data".to_string())
            .with_session(create_test_session())
            .with_observations(vec![])
            .with_continue(false);

        assert_eq!(output.data, "test data");
        assert!(output.session.is_some());
        assert_eq!(output.observations.len(), 0);
        assert!(!output.continue_processing);
    }

    #[test]
    fn test_multiple_observations_from_adapter() {
        let (hooks, event_bus) = create_test_components();
        let adapter = Arc::new(crate::adapters::RawInputAdapter::with_type(
            ObservationType::ToolUse,
        ));
        let handler = UserMessageHandler::new(adapter, hooks, event_bus);
        let session = create_test_session();

        let result = handler.handle("Tool execution", &session);
        assert!(result.is_ok());

        let output = result.unwrap();
        // The handler creates its own UserMessage observation, so we check that
        assert_eq!(output.observations.len(), 1);
        // The observation from the adapter is not added to output, only the one created by handler
        assert_eq!(
            output.observations[0].observation_type,
            ObservationType::UserMessage
        );
    }
}
