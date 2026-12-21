//! MCP server: binds the Unix socket, routes requests, enforces the firewall.
//!
//! The server is the entry point for the Agent & Data Bridge. It receives
//! MCP requests over a per-user Unix socket, dispatches them to the right
//! tool, enforces the DomGate firewall and consent, and logs audit events.
//!
//! The server binds loopback only (a per-user Unix socket); local agents have
//! no external network egress path (AGENTS.md §4.1).

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::os::unix::net::UnixListener;
use std::sync::{Arc, Mutex};

use crate::audit::{AuditLogger, AuditSink};
use crate::config::McpServerConfig;
use crate::consent::ConsentStore;
use crate::firewall::FirewallPolicy;
use crate::mcp::{JsonRpcRequest, JsonRpcResponse, RequestId, ToolsCallParams, ToolsCallResult, ToolsListResult};
use crate::policy::{AuthorizationRequest, PolkitBackend};
use crate::sql::SqlParser;
use crate::tools::{ToolDef, ToolRegistry};

/// Raised when a server operation fails.
#[derive(Debug, thiserror::Error)]
pub enum ServerError {
    /// The socket could not be bound or used.
    #[error("failed to bind socket {path}: {source}")]
    Bind {
        /// The path that failed to bind.
        path: String,
        /// The underlying OS error.
        #[source]
        source: std::io::Error,
    },

    /// A request could not be parsed.
    #[error("failed to parse request: {0}")]
    Parse(String),

    /// The request body was not valid JSON.
    #[error("failed to parse JSON: {0}")]
    Json(String),

    /// An I/O operation failed.
    #[error("io error: {0}")]
    Io(String),

    /// The tool was not found.
    #[error("tool not found: {0}")]
    ToolNotFound(String),

    /// The tool execution failed.
    #[error("tool execution failed: {0}")]
    ToolExecution(String),

    /// Invalid tool input.
    #[error("invalid tool input: {0}")]
    InvalidToolInput(String),

    /// The request was denied by the firewall.
    #[error("firewall: {0}")]
    Firewall(String),

    /// The request was denied by policy.
    #[error("policy: {0}")]
    Policy(String),

    /// The request was denied because consent is required.
    #[error("consent required: {0}")]
    ConsentRequired(String),

    /// An unexpected error occurred.
    #[error("unexpected error: {0}")]
    Other(String),
}

/// Result of a server operation.
pub type Result<T> = std::result::Result<T, ServerError>;

/// Tracks the state of the server.
#[derive(Debug, Clone, Default)]
struct ServerStatus {
    /// The number of tool executions.
    tool_executions: u64,
}

/// Shared state across handler threads.
#[derive(Clone)]
struct SharedState {
    config: Arc<McpServerConfig>,
    registry: Arc<ToolRegistry>,
    audit: Arc<AuditLogger>,
    status: Arc<Mutex<ServerStatus>>,
    /// The polkit backend used to gate system mutations and raw data access.
    polkit: Arc<dyn PolkitBackend>,
    /// The time-bounded consent store for raw data access.
    consent: Arc<Mutex<ConsentStore>>,
}

/// The main MCP server.
///
/// Binds the Unix socket, receives requests, and routes them to the right tool.
pub struct Server {
    state: SharedState,
}

impl Server {
    /// Create a new server from a config.
    pub fn new(config: McpServerConfig) -> Self {
        let registry = build_default_registry();
        let audit = AuditLogger::new(Box::new(crate::audit::StdoutSink));
        let polkit: Arc<dyn PolkitBackend> = Arc::new(crate::polkit::DbusPolkitBackend::new());
        let consent = Arc::new(Mutex::new(ConsentStore::new()));

        let state = SharedState {
            config: Arc::new(config),
            registry: Arc::new(registry),
            audit: Arc::new(audit),
            status: Arc::new(Mutex::new(ServerStatus::default())),
            polkit,
            consent,
        };

        Self { state }
    }

    /// Create a new server from a config with a custom audit sink (for testing).
    pub fn with_sink(config: McpServerConfig, sink: Box<dyn AuditSink>) -> Self {
        let mut server = Self::new(config);
        server.state.audit = Arc::new(AuditLogger::new(sink));
        server
    }

    /// Run the server event loop.
    ///
    /// Binds the Unix socket, then accepts connections and routes them.
    pub fn run(&mut self) -> Result<()> {
        let socket_path = self.state.config.socket_path.clone();

        // Ensure the parent directory exists.
        if let Some(parent) = socket_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        // Remove any stale socket file.
        let _ = std::fs::remove_file(&socket_path);

        // Bind the Unix socket.
        let listener = UnixListener::bind(&socket_path)
            .map_err(|source| ServerError::Bind { path: socket_path.display().to_string(), source })?;

        // Accept loop.
        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    let state = self.state.clone();
                    std::thread::spawn(move || {
                        if let Err(e) = Self::handle_connection(stream, state) {
                            eprintln!("connection error: {e}");
                        }
                    });
                }
                Err(e) => {
                    eprintln!("accept error: {e}");
                }
            }
        }

        Ok(())
    }

    /// Handle a single connection.
    fn handle_connection<S: Read + Write>(mut stream: S, state: SharedState) -> Result<()> {
        let request = read_request(&mut stream)?;

        // Route the request.
        let response = route_request(&request, &state)?;

        write_response(&mut stream, &response)?;
        Ok(())
    }
}

/// Read a JSON-RPC request from the stream.
fn read_request<S: Read>(stream: &mut S) -> Result<JsonRpcRequest> {
    let mut line = String::new();
    stream
        .read_to_string(&mut line)
        .map_err(|e| ServerError::Io(e.to_string()))?;

    let request: JsonRpcRequest = serde_json::from_str(&line)
        .map_err(|e| ServerError::Parse(e.to_string()))?;

    Ok(request)
}

/// Write a JSON-RPC response to the stream.
fn write_response<S: Write>(stream: &mut S, response: &JsonRpcResponse) -> Result<()> {
    let json = serde_json::to_string(response)
        .map_err(|e| ServerError::Json(e.to_string()))?;

    stream
        .write_all(json.as_bytes())
        .map_err(|e| ServerError::Io(e.to_string()))?;

    stream
        .write_all(b"\n")
        .map_err(|e| ServerError::Io(e.to_string()))?;

    stream
        .flush()
        .map_err(|e| ServerError::Io(e.to_string()))?;

    Ok(())
}

/// Route an MCP request to the appropriate handler.
fn route_request(request: &JsonRpcRequest, state: &SharedState) -> Result<JsonRpcResponse> {
    let id = request.id.clone();

    match request.method.as_str() {
        "initialize" => handle_initialize(&id, state),
        "tools/list" => handle_tools_list(&id, state),
        "tools/call" => handle_tools_call(&id, request, state),
        _ => Ok(JsonRpcResponse::error(id, -32601, format!("method not found: {}", request.method))),
    }
}

/// Handle an `initialize` request.
fn handle_initialize(id: &RequestId, _state: &SharedState) -> Result<JsonRpcResponse> {
    let result = serde_json::json!({
        "protocolVersion": "2024-11-05",
        "capabilities": {
            "tools": { "listChanged": false }
        },
        "serverInfo": {
            "name": "os-mcp-server",
            "version": env!("CARGO_PKG_VERSION")
        }
    });

    Ok(JsonRpcResponse::success(id.clone(), result))
}

/// Handle a `tools/list` request.
fn handle_tools_list(id: &RequestId, state: &SharedState) -> Result<JsonRpcResponse> {
    let tools = state.registry.list()
        .iter()
        .map(|t| serde_json::json!({
            "name": t.name,
            "description": t.description,
            "inputSchema": t.input_schema
        }))
        .collect::<Vec<_>>();

    let result = ToolsListResult { tools };
    Ok(JsonRpcResponse::success(id.clone(), serde_json::to_value(result).unwrap_or_default()))
}

/// Handle a `tools/call` request.
fn handle_tools_call(id: &RequestId, request: &JsonRpcRequest, state: &SharedState) -> Result<JsonRpcResponse> {
    let params: ToolsCallParams = serde_json::from_value(request.params.clone())
        .map_err(|e| ServerError::Json(e.to_string()))?;

    // Look up the tool.
    let Some(tool) = state.registry.get(&params.name) else {
        return Ok(JsonRpcResponse::error(id.clone(), -32602, format!("unknown tool: {}", params.name)));
    };

    // Execute the tool.
    let result = execute_tool(tool, &params.arguments, state)?;

    let response = ToolsCallResult::success(result);
    Ok(JsonRpcResponse::success(id.clone(), serde_json::to_value(response).unwrap_or_default()))
}

/// Execute a tool with the given arguments.
///
/// The call passes through the [`gate_tool_call`] chokepoint first: mutating
/// tools require interactive polkit approval, and `query_data` requires a
/// time-bounded consent grant for any query that would reach raw row data.
fn execute_tool(tool: &ToolDef, arguments: &serde_json::Value, state: &SharedState) -> Result<serde_json::Value> {
    // Record the tool invocation in the audit log.
    let _ = state.audit.record(&tool.name, {
        let mut details = BTreeMap::new();
        details.insert("tool".to_string(), tool.name.clone());
        details
    });

    // Gate the call: mutating tools require polkit approval; query_data
    // requires a consent grant for raw row access.
    gate_tool_call(tool, arguments, state)?;

    // Update the status.
    if let Ok(mut status) = state.status.lock() {
        status.tool_executions += 1;
    }

    // For now, all tools are stubs. In a real implementation, this would
    // dispatch to the actual tool logic.
    Ok(serde_json::json!({
        "tool": tool.name,
        "arguments": arguments,
        "status": "stub"
    }))
}

/// The polkit action id that gates a given tool.
///
/// The action ids mirror the `org.domlyos.mcp.*` actions declared in
/// `security/polkit/org.domlyos.os-mcp-server.policy`.
fn polkit_action_for_tool(tool: &str) -> &'static str {
    match tool {
        "propose_config_patch" => "org.domlyos.mcp.config.patch",
        "switch_theme" => "org.domlyos.mcp.theme.switch",
        "manage_pod" => "org.domlyos.mcp.module.load",
        "query_data" => "org.domlyos.mcp.data.read_raw",
        _ => "org.domlyos.mcp.data.read",
    }
}

/// The primary resource a tool call targets (used in the polkit prompt).
///
/// For `query_data` this is the first table the query references; for mutating
/// tools it is the first argument value (a config path, theme name, or pod
/// name).
fn primary_resource(tool: &str, arguments: &serde_json::Value) -> String {
    if tool == "query_data" {
        let sql = arguments
            .get("query")
            .and_then(|v| v.as_str())
            .unwrap_or_default();
        let query = SqlParser::parse(sql);
        return query.tables.first().cloned().unwrap_or_default();
    }

    // For mutating tools, the resource is the first string argument.
    for key in ["path", "theme", "pod"] {
        if let Some(value) = arguments.get(key).and_then(|v| v.as_str()) {
            if !value.is_empty() {
                return value.to_string();
            }
        }
    }
    String::new()
}

/// Gate a tool call before execution.
///
/// Two independent gates apply, depending on the tool:
///
/// 1. **Mutating tools** (`requires_approval`) require interactive polkit
///    approval prior to atomic application. If the polkit outcome is not
///    [`AuthorizationOutcome::Allowed`], the call is rejected.
/// 2. **`query_data`** is subject to the DomGate firewall. A query that the
///    firewall blocks (i.e. one that would reach raw row data) requires a
///    time-bounded consent grant for the primary table; without an active
///    grant, the call is rejected with [`ServerError::ConsentRequired`].
fn gate_tool_call(tool: &ToolDef, arguments: &serde_json::Value, state: &SharedState) -> Result<()> {
    // Gate 1: mutating tools require interactive polkit approval.
    if tool.requires_approval {
        let action = polkit_action_for_tool(&tool.name);
        let resource = primary_resource(&tool.name, arguments);
        let context = format!("tool invocation: {} on {}", tool.name, resource);

        let request = AuthorizationRequest::new(action, resource.clone(), context);
        let outcome = state
            .polkit
            .request(&request)
            .map_err(|e| ServerError::Policy(format!("{e}, action required for system mutation")))?;

        if !outcome.is_allowed() {
            return Err(ServerError::Policy(format!(
                "polkit approval required for action `{action}` (resource: `{resource}`)"
            )));
        }
    }

    // Gate 2: query_data is subject to the DomGate firewall. A query that the
    // firewall blocks (i.e. one that would reach raw row data) requires a
    // time-bounded consent grant for the primary table.
    if tool.name == "query_data" {
        let sql = arguments
            .get("query")
            .and_then(|v| v.as_str())
            .unwrap_or_default();

        if sql.trim().is_empty() {
            return Err(ServerError::InvalidToolInput("query: expected non-empty SQL string".to_string()));
        }

        let decision = FirewallPolicy::new().classify(&SqlParser::parse(sql));
        let _ = state.audit.record(&tool.name, {
            let mut details = BTreeMap::new();
            details.insert("decision".to_string(), if decision.is_allowed() { "allow" } else { "block" }.to_string());
            details
        });

        if decision.is_blocked() {
            let reason = decision.reason().map(|r| r.as_str()).unwrap_or("unknown");
            let resource = primary_resource(&tool.name, arguments);

            // A blocked query may still proceed only under an active, time-bounded
            // consent grant for the primary table.
            let granted = state
                .consent
                .lock()
                .map(|store| store.is_granted(&resource))
                .unwrap_or(false);

            if !granted {
                return Err(ServerError::ConsentRequired(format!(
                    "domgate blocked raw row access (`{reason}`); request time-bounded consent for `{resource}`"
                )));
            }
        }
    }

    Ok(())
}

/// Build the default tool registry with all built-in tools.
fn build_default_registry() -> ToolRegistry {
    let mut registry = ToolRegistry::new();

    // Register read-only tools.
    registry.register(ToolDef::new(
        "get_journal_errors",
        "Read recent journal errors for the specified unit",
        serde_json::json!({
            "type": "object",
            "properties": {
                "unit": { "type": "string", "description": "Systemd unit name" },
                "lines": { "type": "integer", "description": "Number of lines to return" }
            }
        }),
        true,
        false,
    ));

    registry.register(ToolDef::new(
        "inspect_coredump",
        "Inspect a coredump file",
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": { "type": "string", "description": "Path to the coredump file" }
            }
        }),
        true,
        false,
    ));

    registry.register(ToolDef::new(
        "get_resource_pressure",
        "Get resource pressure metrics",
        serde_json::json!({
            "type": "object",
            "properties": {
                "filter": { "type": "string", "description": "Filter by resource type" }
            }
        }),
        true,
        false,
    ));

    registry.register(ToolDef::new(
        "search_os_manual",
        "Search the OS manual for a keyword",
        serde_json::json!({
            "type": "object",
            "properties": {
                "query": { "type": "string", "description": "Search query" }
            }
        }),
        true,
        false,
    ));

    registry.register(ToolDef::new(
        "list_themes",
        "List available themes",
        serde_json::json!({
            "type": "object",
            "properties": {}
        }),
        true,
        false,
    ));

    // query_data is a read-only tool (it never mutates the system), but it is
    // the tool that reaches raw row data. It is therefore subject to the
    // DomGate firewall + consent gating inside execute_tool, rather than the
    // polkit approval gate that mutating tools use.
    registry.register(ToolDef::new(
        "query_data",
        "Execute a SQL query against the local dataset (Schema-Only by default; raw row access requires time-bounded consent)",
        serde_json::json!({
            "type": "object",
            "properties": {
                "query": { "type": "string", "description": "SQL query to execute" }
            },
            "required": ["query"]
        }),
        true,
        false,
    ));

    // Register mutating tools (require approval).
    registry.register(ToolDef::new(
        "propose_config_patch",
        "Apply an atomic config patch",
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": { "type": "string", "description": "Path to the config file" },
                "diff": { "type": "string", "description": "Unified diff" }
            }
        }),
        false,
        true,
    ));

    registry.register(ToolDef::new(
        "switch_theme",
        "Switch the active theme",
        serde_json::json!({
            "type": "object",
            "properties": {
                "theme": { "type": "string", "description": "Theme name" }
            }
        }),
        false,
        true,
    ));

    registry.register(ToolDef::new(
        "manage_pod",
        "Manage a pod (start/stop/restart)",
        serde_json::json!({
            "type": "object",
            "properties": {
                "action": { "type": "string", "description": "Action to perform" },
                "pod": { "type": "string", "description": "Pod name" }
            }
        }),
        false,
        true,
    ));

    registry
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_lists_builtin_tools() {
        let registry = build_default_registry();
        let tools = registry.list();
        assert!(tools.len() >= 8, "expected at least 8 tools, got {}", tools.len());
    }

    #[test]
    fn registry_has_readonly_and_mutating() {
        let registry = build_default_registry();
        let mutating = registry.list()
            .iter()
            .filter(|t| t.is_mutating())
            .count();
        assert!(mutating >= 3, "expected at least 3 mutating tools, got {mutating}");
    }

    #[test]
    fn registry_enforces_three_category_model() {
        let registry = build_default_registry();
        let tools = registry.list();
        let mutating_tool_names: Vec<_> = tools.iter()
            .filter(|t| t.is_mutating())
            .map(|t| t.name.as_str())
            .collect();
        assert!(mutating_tool_names.contains(&"propose_config_patch"));
        assert!(mutating_tool_names.contains(&"switch_theme"));
        assert!(mutating_tool_names.contains(&"manage_pod"));
    }

    #[test]
    fn unknown_tool_returns_error() {
        let state = SharedState {
            config: Arc::new(McpServerConfig::default()),
            registry: Arc::new(build_default_registry()),
            audit: Arc::new(AuditLogger::new(Box::new(crate::audit::MemorySink::new()))),
            status: Arc::new(Mutex::new(ServerStatus::default())),
            polkit: Arc::new(crate::policy::DenyAllBackend),
            consent: Arc::new(Mutex::new(ConsentStore::new())),
        };

        let request = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            id: RequestId::Number(1),
            method: "tools/call".to_string(),
            params: serde_json::json!({
                "name": "nonexistent_tool",
                "arguments": {}
            }),
        };

        let response = route_request(&request, &state).unwrap();
        assert!(response.error.is_some());
    }

    #[test]
    fn unknown_tool_returns_error_response() {
        let state = SharedState {
            config: Arc::new(McpServerConfig::default()),
            registry: Arc::new(build_default_registry()),
            audit: Arc::new(AuditLogger::new(Box::new(crate::audit::MemorySink::new()))),
            status: Arc::new(Mutex::new(ServerStatus::default())),
            polkit: Arc::new(crate::policy::DenyAllBackend),
            consent: Arc::new(Mutex::new(ConsentStore::new())),
        };

        let request = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            id: RequestId::Number(1),
            method: "tools/call".to_string(),
            params: serde_json::json!({
                "name": "nonexistent_tool",
                "arguments": {}
            }),
        };

        let response = route_request(&request, &state).unwrap();
        assert!(response.error.is_some());
    }

    // -- helpers ------------------------------------------------------------

    /// Build a [`SharedState`] with the given polkit backend and consent store.
    fn state_with(polkit: Arc<dyn PolkitBackend>, consent: ConsentStore) -> SharedState {
        SharedState {
            config: Arc::new(McpServerConfig::default()),
            registry: Arc::new(build_default_registry()),
            audit: Arc::new(AuditLogger::new(Box::new(crate::audit::MemorySink::new()))),
            status: Arc::new(Mutex::new(ServerStatus::default())),
            polkit,
            consent: Arc::new(Mutex::new(consent)),
        }
    }

    /// Look up a tool by name and run it, returning the raw result.
    fn call_tool(state: &SharedState, name: &str, arguments: serde_json::Value) -> Result<serde_json::Value> {
        let tool = state.registry.get(name).ok_or_else(|| ServerError::ToolNotFound(name.to_string()))?;
        execute_tool(tool, &arguments, state)
    }

    // -- query_data gating ---------------------------------------------------

    #[test]
    fn query_data_allows_schema_only_query() {
        // An aggregate-only query returns statistics, not rows: the firewall
        // allows it, so no consent is needed.
        let state = state_with(Arc::new(crate::policy::AllowAllBackend), ConsentStore::new());
        let result = call_tool(
            &state,
            "query_data",
            serde_json::json!({ "query": "SELECT COUNT(*) FROM users" }),
        );
        assert!(result.is_ok(), "expected schema-only query to be allowed, got: {result:?}");
    }

    #[test]
    fn query_data_blocks_raw_row_query_without_consent() {
        // A bare-column SELECT reaches raw row data: the firewall blocks it and,
        // without a consent grant, the call is rejected.
        let state = state_with(Arc::new(crate::policy::DenyAllBackend), ConsentStore::new());
        let result = call_tool(
            &state,
            "query_data",
            serde_json::json!({ "query": "SELECT email FROM users" }),
        );
        assert!(result.is_err(), "expected raw row query to be blocked without consent");
        let message = format!("{}", result.unwrap_err());
        assert!(message.contains("consent"), "expected a consent-required error, got: {message}");
    }

    #[test]
    fn query_data_allows_raw_row_query_with_active_consent() {
        // With an active, time-bounded consent grant for the primary table, the
        // blocked query is allowed to proceed.
        let mut consent = ConsentStore::new();
        consent.grant("users", Some(3600), "uid:1000", "test grant");
        let state = state_with(Arc::new(crate::policy::AllowAllBackend), consent);

        let result = call_tool(
            &state,
            "query_data",
            serde_json::json!({ "query": "SELECT email FROM users" }),
        );
        assert!(result.is_ok(), "expected raw row query to be allowed with consent, got: {result:?}");
    }

    #[test]
    fn query_data_rejects_empty_query() {
        let state = state_with(Arc::new(crate::policy::AllowAllBackend), ConsentStore::new());
        let result = call_tool(&state, "query_data", serde_json::json!({ "query": "   " }));
        assert!(result.is_err(), "expected an empty query to be rejected");
    }

    #[test]
    fn query_data_requires_non_object_arguments() {
        // A missing `query` argument is treated as an empty query.
        let state = state_with(Arc::new(crate::policy::AllowAllBackend), ConsentStore::new());
        let result = call_tool(&state, "query_data", serde_json::json!({}));
        assert!(result.is_err(), "expected a missing query argument to be rejected");
    }

    // -- mutating-tool gating -------------------------------------------------

    #[test]
    fn mutating_tool_denied_by_deny_all_backend() {
        // A mutating tool requires polkit approval; a DenyAll backend denies it.
        let state = state_with(Arc::new(crate::policy::DenyAllBackend), ConsentStore::new());
        let result = call_tool(
            &state,
            "propose_config_patch",
            serde_json::json!({ "path": "/etc/domly/test.toml", "diff": "--- a\n+++ b\n" }),
        );
        assert!(result.is_err(), "expected a denied mutating tool to be rejected");
        let message = format!("{}", result.unwrap_err());
        assert!(message.contains("polkit") || message.contains("approval"), "expected a policy error, got: {message}");
    }

    #[test]
    fn mutating_tool_allowed_by_allow_all_backend() {
        // An AllowAll backend approves the mutating tool, so it proceeds.
        let state = state_with(Arc::new(crate::policy::AllowAllBackend), ConsentStore::new());
        let result = call_tool(
            &state,
            "propose_config_patch",
            serde_json::json!({ "path": "/etc/domly/test.toml", "diff": "--- a\n+++ b\n" }),
        );
        assert!(result.is_ok(), "expected an approved mutating tool to proceed, got: {result:?}");
    }

    #[test]
    fn mutating_tool_requires_approval_flag() {
        // The registry marks mutating tools as requiring approval.
        let registry = build_default_registry();
        assert!(registry.requires_approval("propose_config_patch"));
        assert!(registry.requires_approval("switch_theme"));
        assert!(registry.requires_approval("manage_pod"));
        assert!(!registry.requires_approval("query_data"));
        assert!(!registry.requires_approval("get_journal_errors"));
    }

    // -- polkit action / resource mapping -------------------------------------

    #[test]
    fn polkit_action_maps_to_config_patch() {
        assert_eq!(polkit_action_for_tool("propose_config_patch"), "org.domlyos.mcp.config.patch");
    }

    #[test]
    fn polkit_action_maps_to_theme_switch() {
        assert_eq!(polkit_action_for_tool("switch_theme"), "org.domlyos.mcp.theme.switch");
    }

    #[test]
    fn polkit_action_maps_to_data_access() {
        assert_eq!(polkit_action_for_tool("query_data"), "org.domlyos.mcp.data.read_raw");
    }

    #[test]
    fn polkit_action_defaults_to_data_read() {
        assert_eq!(polkit_action_for_tool("unknown_tool"), "org.domlyos.mcp.data.read");
    }

    #[test]
    fn resource_extracts_table_from_query() {
        let args = serde_json::json!({ "query": "SELECT email FROM users" });
        assert_eq!(primary_resource("query_data", &args), "users");
    }

    #[test]
    fn resource_returns_empty_for_no_query() {
        let args = serde_json::json!({});
        assert_eq!(primary_resource("query_data", &args), "");
    }

    #[test]
    fn resource_extracts_first_string_argument_for_mutating_tool() {
        let args = serde_json::json!({ "path": "/etc/domly/config.toml", "other": "value" });
        assert_eq!(primary_resource("propose_config_patch", &args), "/etc/domly/config.toml");
    }

    #[test]
    fn resource_allows_tool_without_arguments() {
        // A tool with no arguments has an empty resource.
        let args = serde_json::json!({});
        assert_eq!(primary_resource("list_themes", &args), "");
    }
}