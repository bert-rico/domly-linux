//! Tool registry and dispatch for the Agent & Data Bridge.
//!
//! Every tool the server exposes is described by a [`ToolDef`] (name,
//! description, input schema) and backed by a handler. The [`ToolRegistry`]
//! holds the definitions and dispatches calls to the right handler.
//!
//! Tools are split into two classes:
//!
//! - **Read-only** tools inspect the system without mutating it (journal
//!   errors, coredump inspection, resource pressure, manual search, theme
//!   listing). They never require polkit approval.
//! - **Mutating** tools change the system (config patches, theme switches, pod
//!   management). They reject arbitrary shell strings, present a unified diff
//!   preview, and require interactive polkit approval prior to atomic
//!   application.

pub mod mutating;
pub mod readonly;


use serde::{Deserialize, Serialize};

/// The outcome of a tool invocation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolResult {
    /// Whether the tool succeeded.
    pub success: bool,
    /// The result payload (JSON value).
    pub payload: serde_json::Value,
    /// A human-readable message (shown to the agent).
    pub message: String,
}

impl ToolResult {
    /// Create a successful result.
    pub fn ok(payload: serde_json::Value, message: impl Into<String>) -> Self {
        Self { success: true, payload, message: message.into() }
    }

    /// Create a failed result.
    pub fn err(message: impl Into<String>) -> Self {
        Self { success: false, payload: serde_json::Value::Null, message: message.into() }
    }
}

/// A tool definition: name, description, input schema, and class.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolDef {
    /// The tool name (used in `tools/list` and `tools/call`).
    pub name: String,
    /// A human-readable description (shown to the agent).
    pub description: String,
    /// The input schema (JSON Schema object).
    pub input_schema: serde_json::Value,
    /// Whether the tool is read-only (does not mutate the system).
    pub readonly: bool,
    /// Whether the tool requires polkit approval.
    pub requires_approval: bool,
}

impl ToolDef {
    /// Create a new tool definition.
    pub fn new(name: impl Into<String>, description: impl Into<String>, input_schema: serde_json::Value, readonly: bool, requires_approval: bool) -> Self {
        Self { name: name.into(), description: description.into(), input_schema, readonly, requires_approval }
    }

    /// Whether the tool mutates the system.
    pub fn is_mutating(&self) -> bool {
        !self.readonly
    }
}

/// The tool registry: holds the definitions and dispatches calls.
#[derive(Debug, Clone, Default)]
pub struct ToolRegistry {
    tools: Vec<ToolDef>,
}

impl ToolRegistry {
    /// Create an empty registry.
    pub fn new() -> Self {
        Self { tools: Vec::new() }
    }

    /// Register a tool definition.
    pub fn register(&mut self, tool: ToolDef) {
        self.tools.push(tool);
    }

    /// Whether the registry has any tools.
    pub fn is_empty(&self) -> bool {
        self.tools.is_empty()
    }

    /// The number of registered tools.
    pub fn len(&self) -> usize {
        self.tools.len()
    }

    /// Look up a tool by name.
    pub fn get(&self, name: &str) -> Option<&ToolDef> {
        self.tools.iter().find(|t| t.name == name)
    }

    /// List all tool definitions (for `tools/list`).
    pub fn list(&self) -> Vec<&ToolDef> {
        self.tools.iter().collect()
    }

    /// Whether a tool is read-only.
    pub fn is_readonly(&self, name: &str) -> bool {
        self.get(name).map(|t| t.readonly).unwrap_or(false)
    }

    /// Whether a tool requires approval.
    pub fn requires_approval(&self, name: &str) -> bool {
        self.get(name).map(|t| t.requires_approval).unwrap_or(false)
    }
}

/// A trait for the tool handler (so it can be mocked in tests).
///
/// The handler is responsible for the actual tool logic; the [`ToolRegistry`]
/// delegates to it.
pub trait ToolHandler: Send + Sync {
    /// Invoke the tool with the given input.
    fn invoke(&self, tool: &str, input: serde_json::Value) -> ToolResult;
}

/// A [`ToolHandler`] that records invocations (for testing).
#[derive(Debug, Clone, Default)]
pub struct RecordingHandler {
    calls: std::sync::Arc<std::sync::Mutex<Vec<RecordedInvocation>>>,
}

/// A single recorded invocation of a [`RecordingHandler`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordedInvocation {
    /// The tool that was invoked.
    pub tool: String,
    /// The input passed to the tool.
    pub input: serde_json::Value,
}

impl RecordingHandler {
    /// Create a new recording handler.
    pub fn new() -> Self {
        Self { calls: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())) }
    }

    /// The recorded invocations, in order.
    pub fn calls(&self) -> Vec<RecordedInvocation> {
        self.calls.lock().map(|c| c.clone()).unwrap_or_default()
    }
}

impl ToolHandler for RecordingHandler {
    fn invoke(&self, tool: &str, input: serde_json::Value) -> ToolResult {
        if let Ok(mut calls) = self.calls.lock() {
            calls.push(RecordedInvocation { tool: tool.to_string(), input });
        }
        ToolResult::ok(serde_json::Value::Null, "recorded")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_registry_is_empty() {
        let registry = ToolRegistry::new();
        assert!(registry.is_empty());
        assert_eq!(registry.len(), 0);
    }

    #[test]
    fn register_adds_tool() {
        let mut registry = ToolRegistry::new();
        let tool = ToolDef::new("test_tool", "A test tool", serde_json::json!({}), true, false);
        registry.register(tool);
        assert_eq!(registry.len(), 1);
    }

    #[test]
    fn get_finds_registered_tool() {
        let mut registry = ToolRegistry::new();
        let tool = ToolDef::new("test_tool", "A test tool", serde_json::json!({}), true, false);
        registry.register(tool);
        assert!(registry.get("test_tool").is_some());
        assert!(registry.get("nonexistent").is_none());
    }

    #[test]
    fn list_returns_all_tools() {
        let mut registry = ToolRegistry::new();
        registry.register(ToolDef::new("tool_a", "Tool A", serde_json::json!({}), true, false));
        registry.register(ToolDef::new("tool_b", "Tool B", serde_json::json!({}), false, true));
        let tools = registry.list();
        assert_eq!(tools.len(), 2);
    }

    #[test]
    fn is_readonly_detects_readonly_tool() {
        let mut registry = ToolRegistry::new();
        registry.register(ToolDef::new("readonly_tool", "A readonly tool", serde_json::json!({}), true, false));
        registry.register(ToolDef::new("mutating_tool", "A mutating tool", serde_json::json!({}), false, true));
        assert!(registry.is_readonly("readonly_tool"));
        assert!(!registry.is_readonly("mutating_tool"));
    }

    #[test]
    fn requires_approval_detects_approval_tool() {
        let mut registry = ToolRegistry::new();
        registry.register(ToolDef::new("readonly_tool", "A readonly tool", serde_json::json!({}), true, false));
        registry.register(ToolDef::new("approval_tool", "An approval tool", serde_json::json!({}), false, true));
        assert!(!registry.requires_approval("readonly_tool"));
        assert!(registry.requires_approval("approval_tool"));
    }

    #[test]
    fn recording_handler_records_invocations() {
        let handler = RecordingHandler::new();
        handler.invoke("test_tool", serde_json::json!({"key": "value"}));
        let calls = handler.calls();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].tool, "test_tool");
    }

    #[test]
    fn tool_result_ok() {
        let result = ToolResult::ok(serde_json::json!({"status": "ok"}), "success");
        assert!(result.success);
        assert_eq!(result.message, "success");
    }

    #[test]
    fn tool_result_err() {
        let result = ToolResult::err("something went wrong");
        assert!(!result.success);
        assert_eq!(result.message, "something went wrong");
    }

    #[test]
    fn is_mutating_detects_mutating_tool() {
        let readonly = ToolDef::new("readonly", "A readonly tool", serde_json::json!({}), true, false);
        let mutating = ToolDef::new("mutating", "A mutating tool", serde_json::json!({}), false, true);
        assert!(!readonly.is_mutating());
        assert!(mutating.is_mutating());
    }
}