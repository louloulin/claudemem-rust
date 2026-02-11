//! User Prompt Submit hook handler for Claude Code integration
//!
//! This hook is called when a user submits a prompt in Claude Code.
//! It allows the plugin to:
//! 1. Query relevant context from memory
//! 2. Inject context into the prompt
//! 3. Log the interaction for future reference

use crate::daemon::DaemonClient;
use crate::error::{PluginError, PluginResult};
use serde::{Deserialize, Serialize};
use tracing::{debug, info, warn};

/// Input data for the UserPromptSubmit hook
#[derive(Debug, Deserialize)]
pub struct UserPromptInput {
    /// Session ID from Claude Code
    pub session_id: String,

    /// Project identifier (optional)
    pub project: Option<String>,

    /// The user's prompt text
    pub user_prompt: String,

    /// Additional context (optional)
    pub context: Option<String>,

    /// Timestamp (ISO 8601 format, optional)
    pub timestamp: Option<String>,
}

/// Response from the UserPromptSubmit hook
#[derive(Debug, Serialize)]
pub struct UserPromptResponse {
    /// Status of the hook execution
    pub status: String,

    /// Context to prepend to the user's prompt (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_to_prepend: Option<String>,

    /// Additional metadata (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,

    /// Error message if status is "error"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Execute the UserPromptSubmit hook
pub async fn execute_user_prompt_submit(
    input: UserPromptInput,
) -> PluginResult<UserPromptResponse> {
    debug!(
        session_id = %input.session_id,
        project = ?input.project,
        prompt_len = input.user_prompt.len(),
        "Executing UserPromptSubmit hook"
    );

    // Create daemon client
    let daemon_client = DaemonClient::new().map_err(|e| {
        warn!("Failed to connect to daemon: {}", e);
        PluginError::DaemonConnection(format!("Failed to connect to daemon: {}", e))
    })?;

    // Step 1: Query relevant context from memory
    let context_to_prepend = match query_relevant_context(
        &daemon_client,
        &input.session_id,
        &input.user_prompt,
        input.project.as_deref(),
    )
    .await
    {
        Ok(context) => {
            if context.is_empty() {
                None
            } else {
                info!("Found relevant context ({} chars)", context.len());
                Some(context)
            }
        }
        Err(e) => {
            warn!("Failed to query context: {}", e);
            None
        }
    };

    // Step 2: Log the interaction (optional, for future analysis)
    if let Err(e) = log_interaction(&daemon_client, &input).await {
        warn!("Failed to log interaction: {}", e);
        // Non-fatal, continue
    }

    // Build response
    let response = UserPromptResponse {
        status: "success".to_string(),
        context_to_prepend,
        metadata: Some(json!({
            "session_id": input.session_id,
            "project": input.project,
            "timestamp": input.timestamp,
        })),
        error: None,
    };

    info!("UserPromptSubmit hook completed successfully");
    Ok(response)
}

/// Query relevant context from memory based on user prompt
async fn query_relevant_context(
    daemon_client: &DaemonClient,
    session_id: &str,
    user_prompt: &str,
    project: Option<&str>,
) -> PluginResult<String> {
    debug!("Querying relevant context for session {}", session_id);

    // Extract keywords from user prompt
    let keywords = extract_keywords(user_prompt);

    // Search for relevant memories
    let search_request = json!({
        "query": keywords.join(" "),
        "session_id": session_id,
        "project": project,
        "limit": 5,
    });

    // Call daemon search API
    let search_result = daemon_client
        .post("/search", search_request)
        .await
        .map_err(|e| PluginError::DaemonRequest(format!("Search failed: {}", e)))?;

    // Format results as context
    let results = search_result
        .get("results")
        .and_then(|r| r.as_array())
        .cloned()
        .unwrap_or_default();

    if results.is_empty() {
        return Ok(String::new());
    }

    let mut context = String::new();
    context.push_str("\n\n### Relevant Context from Previous Sessions\n\n");

    for (i, result) in results.iter().enumerate() {
        let content = result
            .get("content")
            .and_then(|c| c.as_str())
            .unwrap_or("No content");
        let session = result
            .get("session_id")
            .and_then(|s| s.as_str())
            .unwrap_or("unknown");

        context.push_str(&format!(
            "{}. [{}] {}\n",
            i + 1,
            session.chars().take(8).collect::<String>(),
            content.chars().take(200).collect::<String>()
        ));
    }

    Ok(context)
}

/// Extract keywords from user prompt for search
fn extract_keywords(prompt: &str) -> Vec<String> {
    // Simple keyword extraction - remove common stop words
    let stop_words = [
        "the", "a", "an", "is", "are", "was", "were", "be", "been", "being",
        "have", "has", "had", "do", "does", "did", "will", "would", "could",
        "should", "may", "might", "must", "can", "need", "dare", "ought",
        "to", "of", "in", "for", "on", "with", "at", "by", "from", "as",
        "and", "but", "or", "yet", "so", "if", "then", "than", "that",
        "this", "these", "those", "i", "you", "he", "she", "it", "we", "they",
    ];

    prompt
        .to_lowercase()
        .split_whitespace()
        .map(|s| s.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|s| !s.is_empty() && s.len() > 2 && !stop_words.contains(&s))
        .map(|s| s.to_string())
        .collect()
}

/// Log the interaction for future analysis
async fn log_interaction(
    _daemon_client: &DaemonClient,
    input: &UserPromptInput,
) -> PluginResult<()> {
    debug!(
        session_id = %input.session_id,
        "Logging user interaction"
    );

    // TODO: Implement interaction logging
    // This could store the interaction in a separate table
    // for analytics, pattern recognition, etc.

    // For now, just log at debug level
    debug!(
        "User prompt logged: {} chars",
        input.user_prompt.len()
    );

    Ok(())
}
