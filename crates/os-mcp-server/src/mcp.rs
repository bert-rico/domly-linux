//! MCP (Model Context Protocol) protocol layer.
//!
//! The server exposes tools over a JSON-RPC 2.0 interface. The protocol layer
//! is responsible for parsing incoming requests, dispatching them to the right
//! tool, and formatting the response.
//!
//! The server binds loopback only and a per-user Unix socket; local agents
//! have no external network egress path (AGENTS.md §4.1).

use serde::{Deserialize, Serialize};

/// A JSON-RPC 2.0 request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JsonRpcRequest {
    /// The JSON-RPC version (must be "2.0").
    pub jsonrpc: String,
    /// The request ID.
    pub id: RequestId,
    /// The method name.
    pub method: String,
    /// The method parameters.
    pub params: serde_json::Value,
}

/// A JSON-RPC 2.0 request ID.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RequestId {
    /// A numeric ID.
    Number(i64),
    /// A string ID.
    String(String),
}

/// A JSON-RPC 2.0 response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JsonRpcResponse {
    /// The JSON-RPC version (must be "2.0").
    pub jsonrpc: String,
    /// The request ID.
    pub id: RequestId,
    /// The result (mutually exclusive with `error`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
    /// The error (mutually exclusive with `result`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcError>,
}

/// A JSON-RPC 2.0 error.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JsonRpcError {
    /// The error code.
    pub code: i32,
    /// The error message.
    pub message: String,
    /// Additional error data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
}

impl JsonRpcResponse {
    /// Create a successful response.
    pub fn success(id: RequestId, result: serde_json::Value) -> Self {
        Self { jsonrpc: "2.0".to_string(), id, result: Some(result), error: None }
    }

    /// Create an error response.
    pub fn error(id: RequestId, code: i32, message: impl Into<String>) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id,
            result: None,
            error: Some(JsonRpcError { code, message: message.into(), data: None }),
        }
    }
}

/// Standard JSON-RPC error codes.
pub mod error_codes {
    /// Invalid method name.
    pub const METHOD_NOT_FOUND: i32 = -32601;
    /// Invalid method parameters.
    pub const INVALID_PARAMS: i32 = -32602;
    /// Internal error.
    pub const INTERNAL_ERROR: i32 = -32603;
    /// Tool not found.
    pub const TOOL_NOT_FOUND: i32 = -32001;
    /// Tool execution failed.
    pub const TOOL_EXECUTION_FAILED: i32 = -32002;
    /// Invalid tool input.
    pub const INVALID_TOOL_INPUT: i32 = -32003;
    /// Consent required.
    pub const CONSENT_REQUIRED: i32 = -32004;
    /// Consent denied.
    pub const CONSENT_DENIED: i32 = -32005;
    /// Policy denied.
    pub const POLICY_DENIED: i32 = -32006;
    /// Firewalled.
    pub const FIREWALLED: i32 = -32007;
}

/// A tool definition (for `tools/list`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolInfo {
    /// The tool name.
    pub name: String,
    /// A human-readable description.
    pub description: String,
    /// The input schema.
    pub input_schema: serde_json::Value,
}

/// The result of a `tools/list` request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolsListResult {
    /// The list of tools.
    pub tools: Vec<serde_json::Value>,
}

/// The parameters for a `tools/call` request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolsCallParams {
    /// The name of the tool to call.
    pub name: String,
    /// The arguments to pass to the tool.
    pub arguments: serde_json::Value,
}

/// The result of a `tools/call` request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolsCallResult {
    /// Whether the tool succeeded.
    pub is_error: bool,
    /// The tool result (a JSON value).
    pub result: serde_json::Value,
}

impl ToolsCallResult {
    /// Create a successful result.
    pub fn success(result: serde_json::Value) -> Self {
        Self { is_error: false, result }
    }

    /// Create an error result.
    pub fn error(result: serde_json::Value) -> Self {
        Self { is_error: true, result }
    }
}

/// The MCP server name (for `initialize`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Implementation {
    /// The server name.
    pub name: String,
    /// The server version.
    pub version: String,
}

/// The result of an `initialize` request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InitializeResult {
    /// The protocol version.
    #[serde(rename = "protocolVersion")]
    pub protocol_version: String,
    /// The server capabilities.
    pub capabilities: ServerCapabilities,
    /// Server information.
    pub server_info: ServerInfo,
}

/// Server capabilities (for `initialize`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerCapabilities {
    /// The tools capability.
    pub tools: ToolsCapability,
}

/// The tools capability.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolsCapability {
    /// Whether the server supports listing tools.
    #[serde(rename = "listChanged")]
    pub list_changed: bool,
}

/// Server information (for `initialize`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerInfo {
    /// The server name.
    pub name: String,
    /// The server version.
    pub version: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_serialization() {
        let request = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            id: RequestId::Number(1),
            method: "tools/list".to_string(),
            params: serde_json::json!({}),
        };

        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("\"jsonrpc\":\"2.0\""));
        assert!(json.contains("\"method\":\"tools/list\""));
    }

    #[test]
    fn response_success() {
        let response = JsonRpcResponse::success(RequestId::Number(1), serde_json::json!({"status": "ok"}));

        assert!(response.result.is_some());
        assert!(response.error.is_none());
    }

    #[test]
    fn response_error() {
        let response = JsonRpcResponse::error(RequestId::Number(1), error_codes::INVALID_PARAMS, "invalid params");

        assert!(response.result.is_none());
        assert!(response.error.is_some());
        let error = response.error.unwrap();
        assert_eq!(error.code, error_codes::INVALID_PARAMS);
        assert_eq!(error.message, "invalid params");
    }

    #[test]
    fn request_id_numeric() {
        let id = RequestId::Number(42);
        let json = serde_json::to_string(&id).unwrap();
        assert_eq!(json, "42");
    }

    #[test]
    fn request_id_string() {
        let id = RequestId::String("test".to_string());
        let json = serde_json::to_string(&id).unwrap();
        assert_eq!(json, "\"test\"");
    }

    #[test]
    fn request_id_roundtrip() {
        let original = RequestId::Number(100);
        let json = serde_json::to_string(&original).unwrap();
        let parsed: RequestId = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, original);
    }

    #[test]
    fn tools_call_params_serialization() {
        let params = ToolsCallParams {
            name: "get_journal_errors".to_string(),
            arguments: serde_json::json!({"lines": 50}),
        };

        let json = serde_json::to_string(&params).unwrap();
        assert!(json.contains("\"name\":\"get_journal_errors\""));
        let parsed: ToolsCallParams = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.name, "get_journal_errors");
    }

    #[test]
    fn tools_call_result_serialization() {
        let result = ToolsCallResult::success(serde_json::json!({"status": "ok"}));

        assert!(!result.is_error);
        assert_eq!(result.result["status"], "ok");
    }

    #[test]
    fn tools_call_result_error() {
        let result = ToolsCallResult::error(serde_json::json!({"message": "error message"}));

        assert!(result.is_error);
        assert_eq!(result.result["message"], "error message");
    }
}