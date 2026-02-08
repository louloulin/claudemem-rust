use crate::error::McpError;
use crate::prompts::{get_prompt, list_prompts};
use crate::resources::{list_resources, read_resource};
use crate::types::*;
use std::io::{self, BufRead, BufReader, Write};
use std::sync::Arc;
use tracing::{debug, error, info, warn};

/// MCP Server configuration
#[derive(Clone)]
pub struct McpServerConfig {
    pub server_name: String,
    pub server_version: String,
    pub daemon_url: String,
}

impl Default for McpServerConfig {
    fn default() -> Self {
        Self {
            server_name: "claudemem-mcp".to_string(),
            server_version: env!("CARGO_PKG_VERSION").to_string(),
            daemon_url: "http://localhost:37777".to_string(),
        }
    }
}

/// MCP Server
pub struct McpServer {
    config: McpServerConfig,
    http_client: Arc<reqwest::Client>,
    tools: Arc<Vec<ToolDefinition>>,
}

/// Tool definition with handler
struct ToolDefinition {
    name: String,
    description: String,
    input_schema: serde_json::Value,
    handler: ToolHandler,
}

/// Tool handler function type
type ToolHandler = fn(serde_json::Value, &McpServer) -> Result<ToolContent, McpError>;

impl McpServer {
    /// Create a new MCP server
    pub fn new(config: McpServerConfig) -> Self {
        let http_client = Arc::new(reqwest::Client::new());

        // Define available tools
        let tools = vec![
            ToolDefinition {
                name: "__IMPORTANT".to_string(),
                description: r#"3-LAYER WORKFLOW (ALWAYS FOLLOW):
1. search(query) → Get index with IDs (~50-100 tokens/result)
2. timeline(anchor=ID) → Get context around interesting results
3. get_observations([IDs]) → Fetch full details ONLY for filtered IDs
NEVER fetch full details without filtering first. 10x token savings."#.to_string(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {}
                }),
                handler: |_, _| Ok(ToolContent {
                    content: vec![ContentItem::Text {
                        text: r#"# Memory Search Workflow

**3-Layer Pattern (ALWAYS follow this):**

1. **Search** - Get index of results with IDs
   `search(query="...", limit=20, project="...")`
   Returns: Table with IDs, titles, dates (~50-100 tokens/result)

2. **Timeline** - Get context around interesting results
   `timeline(anchor=<ID>, depth_before=3, depth_after=3)`
   Returns: Chronological context showing what was happening

3. **Fetch** - Get full details ONLY for relevant IDs
   `get_observations(ids=[...])`  # ALWAYS batch for 2+ items
   Returns: Complete details (~500-1000 tokens/result)

**Why:** 10x token savings. Never fetch full details without filtering first."#.to_string()
                    }],
                    is_error: Some(false),
                }),
            },
            ToolDefinition {
                name: "search".to_string(),
                description: "Step 1: Search memory. Returns index with IDs. Params: query, limit, project, type, obs_type, dateStart, dateEnd, offset, orderBy".to_string(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "query": {
                            "type": "string",
                            "description": "Search query"
                        },
                        "limit": {
                            "type": "number",
                            "description": "Maximum number of results",
                            "default": 20
                        },
                        "project": {
                            "type": "string",
                            "description": "Filter by project path"
                        }
                    },
                    "additionalProperties": true
                }),
                handler: Self::handle_search,
            },
            ToolDefinition {
                name: "timeline".to_string(),
                description: "Step 2: Get context around results. Params: anchor (observation ID) OR query (finds anchor automatically), depth_before, depth_after, project".to_string(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "anchor": {
                            "oneOf": [{"type": "number"}, {"type": "string"}],
                            "description": "Anchor observation ID"
                        },
                        "query": {
                            "type": "string",
                            "description": "Query to find anchor automatically"
                        },
                        "depth_before": {
                            "type": "number",
                            "description": "Number of items before anchor",
                            "default": 3
                        },
                        "depth_after": {
                            "type": "number",
                            "description": "Number of items after anchor",
                            "default": 3
                        }
                    },
                    "additionalProperties": true
                }),
                handler: Self::handle_timeline,
            },
            ToolDefinition {
                name: "get_observations".to_string(),
                description: "Step 3: Fetch full details for filtered IDs. Params: ids (array of observation IDs, required), orderBy, limit, project".to_string(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "ids": {
                            "type": "array",
                            "items": {"type": "number"},
                            "description": "Array of observation IDs to fetch (required)"
                        },
                        "orderBy": {
                            "type": "string",
                            "description": "Order by field"
                        },
                        "limit": {
                            "type": "number",
                            "description": "Maximum number of results"
                        }
                    },
                    "required": ["ids"],
                    "additionalProperties": true
                }),
                handler: Self::handle_get_observations,
            },
        ];

        Self {
            config,
            http_client,
            tools: Arc::new(tools),
        }
    }

    /// Handle search tool
    fn handle_search(args: serde_json::Value, server: &McpServer) -> Result<ToolContent, McpError> {
        debug!("Search tool called with args: {:?}", args);

        // Call daemon API via POST (search endpoint expects POST with JSON body)
        let response = tokio::runtime::Runtime::new()
            .unwrap()
            .block_on(server.call_daemon_api_post("/api/search", &args))?;

        Ok(ToolContent {
            content: vec![ContentItem::Text { text: response }],
            is_error: Some(false),
        })
    }

    /// Handle timeline tool
    fn handle_timeline(
        args: serde_json::Value,
        server: &McpServer,
    ) -> Result<ToolContent, McpError> {
        debug!("Timeline tool called with args: {:?}", args);

        // Call daemon API via POST (timeline endpoint expects POST with JSON body)
        let response = tokio::runtime::Runtime::new()
            .unwrap()
            .block_on(server.call_daemon_api_post("/api/timeline", &args))?;

        Ok(ToolContent {
            content: vec![ContentItem::Text { text: response }],
            is_error: Some(false),
        })
    }

    /// Handle get_observations tool
    fn handle_get_observations(
        args: serde_json::Value,
        server: &McpServer,
    ) -> Result<ToolContent, McpError> {
        debug!("Get observations tool called with args: {:?}", args);

        let response = tokio::runtime::Runtime::new()
            .unwrap()
            .block_on(server.call_daemon_api_post("/api/observations/batch", &args))?;

        Ok(ToolContent {
            content: vec![ContentItem::Text { text: response }],
            is_error: Some(false),
        })
    }

    /// Call daemon HTTP API (GET)
    async fn call_daemon_api(
        &self,
        endpoint: &str,
        params: &serde_json::Value,
    ) -> Result<String, McpError> {
        let url = format!("{}{}", self.config.daemon_url, endpoint);

        // Convert params to query string
        let query_string = if let Some(obj) = params.as_object() {
            obj.iter()
                .filter_map(|(k, v)| {
                    if v.is_null() {
                        None
                    } else {
                        Some(format!("{}={}", k, v.as_str().unwrap_or(&v.to_string())))
                    }
                })
                .collect::<Vec<_>>()
                .join("&")
        } else {
            String::new()
        };

        let full_url = if query_string.is_empty() {
            url
        } else {
            format!("{}?{}", url, query_string)
        };

        debug!("Calling daemon API: {}", full_url);

        let response = self
            .http_client
            .get(&full_url)
            .send()
            .await
            .map_err(|e| McpError::DaemonNotAvailable(format!("Failed to connect: {}", e)))?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_default();
            return Err(McpError::DaemonNotAvailable(format!(
                "Daemon returned error {}: {}",
                status, error_text
            )));
        }

        let text = response.text().await?;
        Ok(text)
    }

    /// Call daemon HTTP API (POST)
    async fn call_daemon_api_post(
        &self,
        endpoint: &str,
        body: &serde_json::Value,
    ) -> Result<String, McpError> {
        let url = format!("{}{}", self.config.daemon_url, endpoint);

        debug!("Calling daemon API (POST): {}", url);

        let response = self
            .http_client
            .post(&url)
            .json(body)
            .send()
            .await
            .map_err(|e| McpError::DaemonNotAvailable(format!("Failed to connect: {}", e)))?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_default();
            return Err(McpError::DaemonNotAvailable(format!(
                "Daemon returned error {}: {}",
                status, error_text
            )));
        }

        let text = response.text().await?;
        Ok(text)
    }

    /// List available tools
    fn list_tools(&self) -> Vec<Tool> {
        self.tools
            .iter()
            .map(|tool| Tool {
                name: tool.name.clone(),
                description: tool.description.clone(),
                input_schema: tool.input_schema.clone(),
            })
            .collect()
    }

    /// Call a tool
    fn call_tool(&self, name: &str, args: serde_json::Value) -> Result<ToolContent, McpError> {
        let tool = self
            .tools
            .iter()
            .find(|t| t.name == name)
            .ok_or_else(|| McpError::UnknownTool(name.to_string()))?;

        (tool.handler)(args, self)
    }

    /// Process a JSON-RPC request
    pub fn process_request(&self, request: JsonRpcRequest) -> JsonRpcResponse {
        debug!("Processing request: method={}", request.method);

        let result = match request.method.as_str() {
            INITIALIZE => {
                info!("Initialize request received");
                let _init_params: InitializeParams = serde_json::from_value(
                    request.params.unwrap_or_default(),
                )
                .unwrap_or_else(|_| InitializeParams {
                    protocol_version: "2025-03-26".to_string(),
                    capabilities: ClientCapabilities {
                        experimental: None,
                        sampling: None,
                    },
                    client_info: None,
                });

                let result = InitializeResult {
                    protocol_version: "2025-03-26".to_string(),
                    capabilities: ServerCapabilities {
                        tools: Some(ToolsCapability {}),
                        resources: Some(ResourcesCapability {
                            subscribe: false,
                            list_changed: false,
                        }),
                        prompts: Some(PromptsCapability {}),
                    },
                    server_info: Some(ServerInfo {
                        name: self.config.server_name.clone(),
                        version: self.config.server_version.clone(),
                    }),
                };

                serde_json::to_value(result).unwrap()
            }
            LIST_TOOLS => {
                let tools = self.list_tools();
                serde_json::json!({ "tools": tools })
            }
            CALL_TOOL => {
                let params = request.params.unwrap_or_default();
                let name = params["name"]
                    .as_str()
                    .ok_or_else(|| McpError::InvalidRequest("Missing tool name".to_string()));

                let arguments = params
                    .get("arguments")
                    .cloned()
                    .unwrap_or(serde_json::json!({}));

                let tool_result = match name {
                    Ok(tool_name) => self.call_tool(tool_name, arguments),
                    Err(e) => Err(e),
                };

                match tool_result {
                    Ok(content) => serde_json::to_value(content).unwrap(),
                    Err(e) => {
                        return JsonRpcResponse {
                            jsonrpc: "2.0".to_string(),
                            id: request.id,
                            result: None,
                            error: Some(e.to_jsonrpc_error()),
                        };
                    }
                }
            }
            LIST_RESOURCES => {
                let result = list_resources(&self.config.daemon_url);
                match result {
                    Ok(resources) => serde_json::to_value(resources).unwrap(),
                    Err(e) => {
                        return JsonRpcResponse {
                            jsonrpc: "2.0".to_string(),
                            id: request.id,
                            result: None,
                            error: Some(e.to_jsonrpc_error()),
                        };
                    }
                }
            }
            READ_RESOURCE => {
                let params = request.params.unwrap_or_default();
                let uri = params["uri"]
                    .as_str()
                    .ok_or_else(|| McpError::InvalidRequest("Missing URI".to_string()));

                let resource_result = match uri {
                    Ok(uri_str) => read_resource(&self.config.daemon_url, uri_str),
                    Err(e) => Err(e),
                };

                match resource_result {
                    Ok(contents) => serde_json::to_value(contents).unwrap(),
                    Err(e) => {
                        return JsonRpcResponse {
                            jsonrpc: "2.0".to_string(),
                            id: request.id,
                            result: None,
                            error: Some(e.to_jsonrpc_error()),
                        };
                    }
                }
            }
            LIST_PROMPTS => {
                let result = list_prompts();
                match result {
                    Ok(prompts) => serde_json::to_value(prompts).unwrap(),
                    Err(e) => {
                        return JsonRpcResponse {
                            jsonrpc: "2.0".to_string(),
                            id: request.id,
                            result: None,
                            error: Some(e.to_jsonrpc_error()),
                        };
                    }
                }
            }
            GET_PROMPT => {
                let params = request.params.unwrap_or_default();
                let name = params["name"]
                    .as_str()
                    .ok_or_else(|| McpError::InvalidRequest("Missing prompt name".to_string()));

                let arguments = params.get("arguments").cloned();

                let prompt_result = match name {
                    Ok(prompt_name) => get_prompt(prompt_name, arguments),
                    Err(e) => Err(e),
                };

                match prompt_result {
                    Ok(prompt) => serde_json::to_value(prompt).unwrap(),
                    Err(e) => {
                        return JsonRpcResponse {
                            jsonrpc: "2.0".to_string(),
                            id: request.id,
                            result: None,
                            error: Some(e.to_jsonrpc_error()),
                        };
                    }
                }
            }
            _ => {
                warn!("Unknown method: {}", request.method);
                return JsonRpcResponse {
                    jsonrpc: "2.0".to_string(),
                    id: request.id,
                    result: None,
                    error: Some(JsonRpcError {
                        code: -32601,
                        message: format!("Method not found: {}", request.method),
                        data: None,
                    }),
                };
            }
        };

        JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id: request.id,
            result: Some(result),
            error: None,
        }
    }

    /// Run the MCP server (stdio transport)
    pub fn run(&self) -> Result<(), McpError> {
        info!("Starting MCP server: {}", self.config.server_name);
        info!("Daemon URL: {}", self.config.daemon_url);

        let stdin = io::stdin();
        let stdout = io::stdout();
        let reader = BufReader::new(stdin.lock());
        let mut writer = stdout.lock();

        // Check daemon availability
        let daemon_available = tokio::runtime::Runtime::new()
            .unwrap()
            .block_on(self.check_daemon_connection());

        if daemon_available {
            info!("Daemon is available at {}", self.config.daemon_url);
        } else {
            warn!("Daemon not available at {}", self.config.daemon_url);
            warn!("Tools will fail until daemon is started");
            warn!("Start daemon with: claudemem-daemon start");
        }

        for line in reader.lines() {
            let line = line.map_err(|e| McpError::Io(e))?;

            // Skip empty lines
            if line.trim().is_empty() {
                continue;
            }

            debug!("Received request: {}", line);

            // Parse request
            let request: JsonRpcRequest = serde_json::from_str(&line)
                .map_err(|e| {
                    error!("Failed to parse request: {}", e);
                    e
                })
                .unwrap();

            // Process request
            let response = self.process_request(request);

            // Send response
            let response_json = serde_json::to_string(&response).map_err(|e| {
                error!("Failed to serialize response: {}", e);
                e
            })?;

            writeln!(writer, "{}", response_json).map_err(|e| {
                error!("Failed to write response: {}", e);
                e
            })?;
            writer.flush().map_err(|e| {
                error!("Failed to flush response: {}", e);
                e
            })?;

            debug!("Sent response");
        }

        Ok(())
    }

    /// Check daemon connection
    async fn check_daemon_connection(&self) -> bool {
        let url = format!("{}/api/health", self.config.daemon_url);
        self.http_client.get(&url).send().await.is_ok()
    }
}
