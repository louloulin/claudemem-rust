use thiserror::Error;

/// MCP Server errors
#[derive(Error, Debug)]
pub enum McpError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON serialization error: {0}")]
    JsonSerialization(#[from] serde_json::Error),

    #[error("HTTP client error: {0}")]
    HttpError(#[from] reqwest::Error),

    #[error("Unknown tool: {0}")]
    UnknownTool(String),

    #[error("Tool execution failed: {0}")]
    #[expect(dead_code, reason = "Reserved for future tool execution error")]
    ToolExecutionFailed(String),

    #[error("Invalid request: {0}")]
    InvalidRequest(String),

    #[error("Daemon not available: {0}")]
    DaemonNotAvailable(String),

    #[error("Daemon error: {0}")]
    DaemonError(String),

    #[error("Store error: {0}")]
    #[expect(dead_code, reason = "Reserved for future store error")]
    StoreError(String),
}

impl McpError {
    /// Convert to JSON-RPC error code
    pub fn to_jsonrpc_code(&self) -> i32 {
        match self {
            McpError::InvalidRequest(_) => -32600,      // Invalid Request
            McpError::UnknownTool(_) => -32601,         // Method not found
            McpError::JsonSerialization(_) => -32700,   // Parse error
            McpError::ToolExecutionFailed(_) => -32603, // Internal error
            _ => -32603,                                // Internal error
        }
    }

    /// Convert to JSON-RPC error
    pub fn to_jsonrpc_error(&self) -> super::types::JsonRpcError {
        super::types::JsonRpcError {
            code: self.to_jsonrpc_code(),
            message: self.to_string(),
            data: None,
        }
    }
}
