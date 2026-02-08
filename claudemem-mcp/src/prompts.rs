//! MCP Prompts API implementation
//!
//! Provides pre-defined prompt templates for common Claude Code operations.

use crate::error::McpError;
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Prompt definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Prompt {
    pub name: String,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arguments: Option<Vec<PromptArgument>>,
}

/// Prompt argument definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptArgument {
    pub name: String,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
}

/// List prompts result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListPromptsResult {
    pub prompts: Vec<Prompt>,
}

/// Get prompt result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetPromptResult {
    pub description: String,
    pub messages: Vec<PromptMessage>,
}

/// Prompt message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptMessage {
    pub role: String,
    pub content: PromptContent,
}

/// Prompt content
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PromptContent {
    Text { text: String },
    Image { data: String, mime_type: String },
}

/// Available prompt templates
pub const PROMPT_SUMMARIZE: &str = "summarize";
pub const PROMPT_SEARCH_HELP: &str = "search-help";
pub const PROMPT_SESSION_CONTEXT: &str = "session-context";
pub const PROMPT_CODE_ANALYSIS: &str = "code-analysis";

/// List all available prompts
pub fn list_prompts() -> Result<ListPromptsResult, McpError> {
    debug!("Listing all available prompts");

    let prompts = vec![
        Prompt {
            name: PROMPT_SUMMARIZE.to_string(),
            description: "Summarize observations from memory".to_string(),
            arguments: Some(vec![
                PromptArgument {
                    name: "max_items".to_string(),
                    description: "Maximum number of observations to summarize (default: 10)"
                        .to_string(),
                    required: Some(false),
                },
                PromptArgument {
                    name: "focus".to_string(),
                    description:
                        "Focus area for summarization (e.g., 'errors', 'decisions', 'patterns')"
                            .to_string(),
                    required: Some(false),
                },
            ]),
        },
        Prompt {
            name: PROMPT_SEARCH_HELP.to_string(),
            description: "Get guidance on effective memory search strategies".to_string(),
            arguments: Some(vec![PromptArgument {
                name: "query_type".to_string(),
                description: "Type of query: 'semantic', 'keyword', 'timeline', or 'hybrid'"
                    .to_string(),
                required: Some(false),
            }]),
        },
        Prompt {
            name: PROMPT_SESSION_CONTEXT.to_string(),
            description: "Extract and structure session context from memory".to_string(),
            arguments: Some(vec![
                PromptArgument {
                    name: "session_id".to_string(),
                    description: "Session ID to extract context from (default: current session)"
                        .to_string(),
                    required: Some(false),
                },
                PromptArgument {
                    name: "include_observations".to_string(),
                    description: "Whether to include observation details (default: true)"
                        .to_string(),
                    required: Some(false),
                },
            ]),
        },
        Prompt {
            name: PROMPT_CODE_ANALYSIS.to_string(),
            description: "Analyze code patterns and decisions from memory".to_string(),
            arguments: Some(vec![
                PromptArgument {
                    name: "language".to_string(),
                    description: "Programming language to focus on (e.g., 'rust', 'typescript')"
                        .to_string(),
                    required: Some(false),
                },
                PromptArgument {
                    name: "aspect".to_string(),
                    description: "Analysis aspect: 'patterns', 'decisions', 'errors', or 'all'"
                        .to_string(),
                    required: Some(false),
                },
            ]),
        },
    ];

    Ok(ListPromptsResult { prompts })
}

/// Get a specific prompt template by name
pub fn get_prompt(
    name: &str,
    args: Option<serde_json::Value>,
) -> Result<GetPromptResult, McpError> {
    debug!(%name, "Getting prompt template");

    match name {
        PROMPT_SUMMARIZE => Ok(summarize_prompt(args)),
        PROMPT_SEARCH_HELP => Ok(search_help_prompt(args)),
        PROMPT_SESSION_CONTEXT => Ok(session_context_prompt(args)),
        PROMPT_CODE_ANALYSIS => Ok(code_analysis_prompt(args)),
        _ => Err(McpError::InvalidRequest(format!(
            "Unknown prompt: {}",
            name
        ))),
    }
}

/// Summarize prompt template
fn summarize_prompt(args: Option<serde_json::Value>) -> GetPromptResult {
    let max_items = args
        .as_ref()
        .and_then(|a| a.get("max_items"))
        .and_then(|v| v.as_u64())
        .unwrap_or(10) as usize;

    let focus = args
        .as_ref()
        .and_then(|a| a.get("focus"))
        .and_then(|v| v.as_str())
        .unwrap_or("general");

    GetPromptResult {
        description: format!(
            "Summarize up to {} observations focusing on {}",
            max_items, focus
        ),
        messages: vec![PromptMessage {
            role: "user".to_string(),
            content: PromptContent::Text {
                text: format!(
                    r#"Please provide a concise summary of the most recent {} observations from memory, focusing on {}.

Organize your summary by:
1. **Key Activities** - What work was done
2. **Decisions Made** - Important choices and rationale
3. **Issues Found** - Any errors or problems encountered
4. **Next Steps** - Planned work or blockers

Keep the summary actionable and forward-looking."#,
                    max_items, focus
                ),
            },
        }],
    }
}

/// Search help prompt template
fn search_help_prompt(args: Option<serde_json::Value>) -> GetPromptResult {
    let query_type = args
        .as_ref()
        .and_then(|a| a.get("query_type"))
        .and_then(|v| v.as_str())
        .unwrap_or("hybrid");

    GetPromptResult {
        description: format!("Search guidance for {} queries", query_type),
        messages: vec![PromptMessage {
            role: "user".to_string(),
            content: PromptContent::Text {
                text: format!(
                    r#"I need help with {} search queries in the memory system.

**Available Search Strategies:**

1. **Semantic Search** - Find conceptually similar content
   - Best for: Exploring topics, finding related ideas
   - Query tips: Use natural language, describe concepts
   - Example: "database connection issues"

2. **Keyword Search** - Exact term matching
   - Best for: Finding specific references, exact phrases
   - Query tips: Use precise technical terms
   - Example: "ECONNREFUSED error on port 5432"

3. **Timeline Search** - Chronological context
   - Best for: Understanding what happened when
   - Query tips: Start with semantic, then timeline around results
   - Example: "timeline around observation ID xyz"

4. **Hybrid Search** (Recommended) - Combine semantic + keyword
   - Best for: Most queries, balances recall and precision
   - Query tips: Start broad, then filter
   - Example: "authentication problems in API routes"

**Current query type:** {}

Please provide search query suggestions and strategies based on this guidance."#,
                    query_type, query_type
                ),
            },
        }],
    }
}

/// Session context prompt template
fn session_context_prompt(args: Option<serde_json::Value>) -> GetPromptResult {
    let include_obs = args
        .as_ref()
        .and_then(|a| a.get("include_observations"))
        .and_then(|v| v.as_bool())
        .unwrap_or(true);

    GetPromptResult {
        description: "Extract structured session context from memory".to_string(),
        messages: vec![PromptMessage {
            role: "user".to_string(),
            content: PromptContent::Text {
                text: format!(
                    r#"Please extract and structure the session context from memory.

**Include observation details:** {}

Provide the following structure:

1. **Session Overview**
   - Session ID and date range
   - Primary objective
   - Key participants/actors

2. **Work Completed**
   - Features implemented
   - Tests added
   - Documentation created

3. **Decisions & Rationale**
   - Architectural choices
   - Technical trade-offs
   - Reversibility notes

4. **Issues & Resolutions**
   - Errors encountered
   - Root causes identified
   - Fixes applied

5. **Next Steps & Blockers**
   - Planned work
   - Outstanding issues
   - Dependencies

Format the output as structured text suitable for project documentation."#,
                    include_obs
                ),
            },
        }],
    }
}

/// Code analysis prompt template
fn code_analysis_prompt(args: Option<serde_json::Value>) -> GetPromptResult {
    let language = args
        .as_ref()
        .and_then(|a| a.get("language"))
        .and_then(|v| v.as_str())
        .unwrap_or("rust");

    let aspect = args
        .as_ref()
        .and_then(|a| a.get("aspect"))
        .and_then(|v| v.as_str())
        .unwrap_or("all");

    GetPromptResult {
        description: format!("Analyze {} code patterns and decisions", language),
        messages: vec![PromptMessage {
            role: "user".to_string(),
            content: PromptContent::Text {
                text: format!(
                    r#"Please analyze {} code patterns and decisions from memory, focusing on: {}.

**Analysis Framework:**

1. **Design Patterns**
   - Architectural patterns used (MVC, repository, etc.)
   - Idiomatic language features
   - Anti-patterns to avoid

2. **Decision Rationale**
   - Why specific approaches were chosen
   - Trade-offs considered
   - Alternatives evaluated

3. **Code Quality**
   - Error handling patterns
   - Testing approach
   - Documentation standards

4. **Performance Considerations**
   - Optimization strategies
   - Bottleneck identifications
   - Resource management

**Language:** {}
**Aspect:** {}

Provide actionable insights and recommendations for improving code quality based on this analysis."#,
                    language, aspect, language, aspect
                ),
            },
        }],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list_prompts() {
        let result = list_prompts().unwrap();
        assert_eq!(result.prompts.len(), 4);

        let prompt_names: Vec<_> = result.prompts.iter().map(|p| &p.name).collect();
        assert!(prompt_names.contains(&&PROMPT_SUMMARIZE.to_string()));
        assert!(prompt_names.contains(&&PROMPT_SEARCH_HELP.to_string()));
        assert!(prompt_names.contains(&&PROMPT_SESSION_CONTEXT.to_string()));
        assert!(prompt_names.contains(&&PROMPT_CODE_ANALYSIS.to_string()));
    }

    #[test]
    fn test_get_summarize_prompt() {
        let result = get_prompt(PROMPT_SUMMARIZE, None).unwrap();
        assert!(result.description.contains("10"));
        assert_eq!(result.messages.len(), 1);
        assert_eq!(result.messages[0].role, "user");
    }

    #[test]
    fn test_get_summarize_prompt_with_args() {
        let args = serde_json::json!({
            "max_items": 20,
            "focus": "errors"
        });

        let result = get_prompt(PROMPT_SUMMARIZE, Some(args)).unwrap();
        assert!(result.description.contains("20"));
        assert!(result.description.contains("errors"));
    }

    #[test]
    fn test_get_search_help_prompt() {
        let result = get_prompt(PROMPT_SEARCH_HELP, None).unwrap();
        assert!(result.description.contains("hybrid"));
        assert_eq!(result.messages[0].role, "user");
    }

    #[test]
    fn test_get_session_context_prompt() {
        let result = get_prompt(PROMPT_SESSION_CONTEXT, None).unwrap();
        assert!(result.description.contains("session context"));
        assert_eq!(result.messages.len(), 1);
    }

    #[test]
    fn test_get_code_analysis_prompt() {
        let args = serde_json::json!({
            "language": "rust",
            "aspect": "patterns"
        });

        let result = get_prompt(PROMPT_CODE_ANALYSIS, Some(args)).unwrap();
        assert!(result.description.contains("rust"));
        assert_eq!(result.messages[0].role, "user");
    }

    #[test]
    fn test_get_unknown_prompt() {
        let result = get_prompt("unknown", None);
        assert!(result.is_err());
    }

    #[test]
    fn test_prompt_arguments() {
        let result = list_prompts().unwrap();

        let summarize = result
            .prompts
            .iter()
            .find(|p| p.name == PROMPT_SUMMARIZE)
            .unwrap();
        assert!(summarize.arguments.is_some());
        let args = summarize.arguments.as_ref().unwrap();
        assert_eq!(args.len(), 2);
        assert_eq!(args[0].name, "max_items");
        assert_eq!(args[1].name, "focus");
    }
}
