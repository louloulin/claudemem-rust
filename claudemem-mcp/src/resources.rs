//! MCP Resources API implementation
//!
//! Provides static resource access for sessions and summaries.

use crate::error::McpError;
use crate::types::ResourceContents;
use serde::{Deserialize, Serialize};
use tracing::{debug, warn};

/// Resource definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resource {
    pub uri: String,
    pub name: String,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
}

/// List resources result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListResourcesResult {
    pub resources: Vec<Resource>,
}

/// Resource URI parser
#[derive(Debug, Clone)]
pub enum ParsedUri {
    SessionsList,
    Session(String),
    SummariesList,
    Summary(String),
    Unknown,
}

impl ParsedUri {
    /// Parse a resource URI
    pub fn parse(uri: &str) -> Self {
        if !uri.starts_with("claudemem://") {
            return ParsedUri::Unknown;
        }

        let path = &uri["claudemem://".len()..];

        match path {
            "sessions" => ParsedUri::SessionsList,
            "summaries" => ParsedUri::SummariesList,
            _ => {
                // Parse sessions/{id} or summaries/{id}
                if let Some(rest) = path.strip_prefix("sessions/") {
                    if !rest.is_empty() {
                        return ParsedUri::Session(rest.to_string());
                    }
                }
                if let Some(rest) = path.strip_prefix("summaries/") {
                    if !rest.is_empty() {
                        return ParsedUri::Summary(rest.to_string());
                    }
                }
                ParsedUri::Unknown
            }
        }
    }
}

/// List available resources
pub fn list_resources(_daemon_url: &str) -> Result<ListResourcesResult, McpError> {
    debug!("Listing resources");

    let resources = vec![
        Resource {
            uri: "claudemem://sessions".to_string(),
            name: "Sessions".to_string(),
            description: "List all conversation sessions".to_string(),
            mime_type: Some("application/json".to_string()),
        },
        Resource {
            uri: "claudemem://summaries".to_string(),
            name: "Summaries".to_string(),
            description: "List all conversation summaries".to_string(),
            mime_type: Some("application/json".to_string()),
        },
    ];

    Ok(ListResourcesResult { resources })
}

/// Read a resource by URI
pub fn read_resource(daemon_url: &str, uri: &str) -> Result<ResourceContents, McpError> {
    debug!("Reading resource: {}", uri);

    let parsed_uri = ParsedUri::parse(uri);

    match parsed_uri {
        ParsedUri::SessionsList => {
            // Fetch sessions from daemon
            let url = format!("{}/api/sessions", daemon_url);
            let response = reqwest::blocking::get(&url)
                .map_err(|e| McpError::DaemonError(format!("Failed to fetch sessions: {}", e)))?;

            if !response.status().is_success() {
                return Err(McpError::DaemonError(format!(
                    "Daemon returned error: {}",
                    response.status()
                )));
            }

            let text = response
                .text()
                .map_err(|e| McpError::DaemonError(format!("Failed to read response: {}", e)))?;

            Ok(ResourceContents {
                uri: uri.to_string(),
                text: Some(text),
                blob: None,
            })
        }
        ParsedUri::Session(id) => {
            // Fetch single session from daemon
            let url = format!("{}/api/sessions/{}", daemon_url, id);
            let response = reqwest::blocking::get(&url).map_err(|e| {
                McpError::DaemonError(format!("Failed to fetch session {}: {}", id, e))
            })?;

            if !response.status().is_success() {
                return Err(McpError::DaemonError(format!(
                    "Daemon returned error: {}",
                    response.status()
                )));
            }

            let text = response
                .text()
                .map_err(|e| McpError::DaemonError(format!("Failed to read response: {}", e)))?;

            Ok(ResourceContents {
                uri: uri.to_string(),
                text: Some(text),
                blob: None,
            })
        }
        ParsedUri::SummariesList => {
            // Fetch summaries from daemon
            let url = format!("{}/api/summaries", daemon_url);
            let response = reqwest::blocking::get(&url)
                .map_err(|e| McpError::DaemonError(format!("Failed to fetch summaries: {}", e)))?;

            if !response.status().is_success() {
                return Err(McpError::DaemonError(format!(
                    "Daemon returned error: {}",
                    response.status()
                )));
            }

            let text = response
                .text()
                .map_err(|e| McpError::DaemonError(format!("Failed to read response: {}", e)))?;

            Ok(ResourceContents {
                uri: uri.to_string(),
                text: Some(text),
                blob: None,
            })
        }
        ParsedUri::Summary(id) => {
            // Fetch single summary from daemon
            let url = format!("{}/api/summaries/{}", daemon_url, id);
            let response = reqwest::blocking::get(&url).map_err(|e| {
                McpError::DaemonError(format!("Failed to fetch summary {}: {}", id, e))
            })?;

            if !response.status().is_success() {
                return Err(McpError::DaemonError(format!(
                    "Daemon returned error: {}",
                    response.status()
                )));
            }

            let text = response
                .text()
                .map_err(|e| McpError::DaemonError(format!("Failed to read response: {}", e)))?;

            Ok(ResourceContents {
                uri: uri.to_string(),
                text: Some(text),
                blob: None,
            })
        }
        ParsedUri::Unknown => {
            warn!("Unknown resource URI: {}", uri);
            Err(McpError::InvalidRequest(format!(
                "Unknown resource URI: {}",
                uri
            )))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_sessions_list() {
        let uri = "claudemem://sessions";
        let parsed = ParsedUri::parse(uri);
        assert!(matches!(parsed, ParsedUri::SessionsList));
    }

    #[test]
    fn test_parse_session_with_id() {
        let uri = "claudemem://sessions/abc123";
        let parsed = ParsedUri::parse(uri);
        assert!(matches!(parsed, ParsedUri::Session(id) if id == "abc123"));
    }

    #[test]
    fn test_parse_summaries_list() {
        let uri = "claudemem://summaries";
        let parsed = ParsedUri::parse(uri);
        assert!(matches!(parsed, ParsedUri::SummariesList));
    }

    #[test]
    fn test_parse_summary_with_id() {
        let uri = "claudemem://summaries/xyz789";
        let parsed = ParsedUri::parse(uri);
        assert!(matches!(parsed, ParsedUri::Summary(id) if id == "xyz789"));
    }

    #[test]
    fn test_parse_unknown_uri() {
        let uri = "claudemem://unknown";
        let parsed = ParsedUri::parse(uri);
        assert!(matches!(parsed, ParsedUri::Unknown));
    }

    #[test]
    fn test_parse_invalid_scheme() {
        let uri = "other://sessions";
        let parsed = ParsedUri::parse(uri);
        assert!(matches!(parsed, ParsedUri::Unknown));
    }

    #[test]
    fn test_list_resources() {
        let result = list_resources("http://localhost:37777").unwrap();
        assert_eq!(result.resources.len(), 2);
        assert_eq!(result.resources[0].uri, "claudemem://sessions");
        assert_eq!(result.resources[1].uri, "claudemem://summaries");
    }
}
