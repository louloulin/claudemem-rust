#[cfg(test)]
mod tests {
    use crate::prompts::{get_prompt, list_prompts, PROMPT_SEARCH_HELP, PROMPT_SUMMARIZE};
    use crate::resources::{list_resources, ParsedUri};
    use crate::server::{McpServer, McpServerConfig};
    use crate::types::*;

    #[test]
    fn test_tool_definition_serialization() {
        let tool = Tool {
            name: "search".to_string(),
            description: "Search memory".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "query": {"type": "string"}
                }
            }),
        };

        let json = serde_json::to_string(&tool).unwrap();
        assert!(json.contains("\"name\":\"search\""));
        assert!(json.contains("\"description\":\"Search memory\""));
    }

    #[test]
    fn test_jsonrpc_request() {
        let req = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            id: RequestId::Number(1),
            method: "tools/list".to_string(),
            params: None,
        };

        let json = serde_json::to_string(&req).unwrap();
        let parsed: JsonRpcRequest = serde_json::from_str(&json).unwrap();

        assert_eq!(parsed.method, "tools/list");
        match parsed.id {
            RequestId::Number(n) => assert_eq!(n, 1),
            _ => panic!("Expected number ID"),
        }
    }

    #[test]
    fn test_jsonrpc_response() {
        let resp = JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id: RequestId::String("test-1".to_string()),
            result: Some(serde_json::json!({
                "tools": []
            })),
            error: None,
        };

        let json = serde_json::to_string(&resp).unwrap();
        assert!(json.contains("\"jsonrpc\":\"2.0\""));
        assert!(json.contains("\"tools\":[]"));
    }

    #[test]
    fn test_server_capabilities() {
        let caps = ServerCapabilities {
            tools: Some(ToolsCapability {}),
            resources: Some(ResourcesCapability {
                subscribe: false,
                list_changed: true,
            }),
            prompts: Some(PromptsCapability {}),
        };

        let json = serde_json::to_string(&caps).unwrap();
        assert!(json.contains("\"tools\":{}"));
        assert!(json.contains("\"resources\":"));
        assert!(json.contains("\"prompts\":{}"));
    }

    #[test]
    fn test_resources_list() {
        let result = list_resources("http://localhost:37777").unwrap();
        assert_eq!(result.resources.len(), 2);
        assert_eq!(result.resources[0].uri, "claudemem://sessions");
        assert_eq!(result.resources[1].uri, "claudemem://summaries");
    }

    #[test]
    fn test_uri_parsing() {
        assert!(matches!(
            ParsedUri::parse("claudemem://sessions"),
            ParsedUri::SessionsList
        ));
        assert!(matches!(
            ParsedUri::parse("claudemem://sessions/abc123"),
            ParsedUri::Session(id) if id == "abc123"
        ));
        assert!(matches!(
            ParsedUri::parse("claudemem://summaries"),
            ParsedUri::SummariesList
        ));
        assert!(matches!(
            ParsedUri::parse("claudemem://summaries/xyz789"),
            ParsedUri::Summary(id) if id == "xyz789"
        ));
        assert!(matches!(
            ParsedUri::parse("claudemem://unknown"),
            ParsedUri::Unknown
        ));
    }

    #[test]
    fn test_prompts_list() {
        let result = list_prompts().unwrap();
        assert_eq!(result.prompts.len(), 4);
    }

    #[test]
    fn test_get_summarize_prompt() {
        let result = get_prompt(PROMPT_SUMMARIZE, None).unwrap();
        assert!(result.description.contains("Summarize"));
        assert_eq!(result.messages.len(), 1);
        assert_eq!(result.messages[0].role, "user");
    }

    #[test]
    fn test_get_search_help_prompt() {
        let result = get_prompt(PROMPT_SEARCH_HELP, None).unwrap();
        assert!(result.description.contains("Search guidance"));
        assert_eq!(result.messages.len(), 1);
    }

    #[test]
    fn test_server_initialize_with_prompts() {
        let server = McpServer::new(McpServerConfig::default());

        let init_req = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            id: RequestId::Number(1),
            method: INITIALIZE.to_string(),
            params: Some(serde_json::json!({
                "protocolVersion": "2025-03-26",
                "capabilities": {},
                "clientInfo": {
                    "name": "test-client",
                    "version": "1.0.0"
                }
            })),
        };

        let response = server.process_request(init_req);
        assert!(response.result.is_some());
        assert!(response.error.is_none());

        let result_json = response.result.unwrap();
        assert!(result_json["capabilities"]["prompts"].is_object());
    }

    #[test]
    fn test_server_list_prompts() {
        let server = McpServer::new(McpServerConfig::default());

        let req = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            id: RequestId::Number(1),
            method: LIST_PROMPTS.to_string(),
            params: None,
        };

        let response = server.process_request(req);
        assert!(response.result.is_some());
        assert!(response.error.is_none());

        let result_json = response.result.unwrap();
        assert!(result_json["prompts"].is_array());
        let prompts = result_json["prompts"].as_array().unwrap();
        assert_eq!(prompts.len(), 4);
    }

    #[test]
    fn test_server_get_prompt() {
        let server = McpServer::new(McpServerConfig::default());

        let req = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            id: RequestId::Number(1),
            method: GET_PROMPT.to_string(),
            params: Some(serde_json::json!({
                "name": PROMPT_SUMMARIZE,
                "arguments": {
                    "max_items": 5,
                    "focus": "errors"
                }
            })),
        };

        let response = server.process_request(req);
        assert!(response.result.is_some());
        assert!(response.error.is_none());

        let result_json = response.result.unwrap();
        assert!(result_json["description"].is_string());
        assert!(result_json["messages"].is_array());
    }
}
