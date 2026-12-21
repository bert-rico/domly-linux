//! Structured error taxonomy for the os-mcp-server control plane.
//!
//! os-mcp-server is a security-critical bridge: every error path must be
//! explicit, and no error message may ever contain raw row data or secret
//! material. This module defines the error type used across the crate.

/// Convenience alias for results inside os-mcp-server.
pub type Result<T> = std::result::Result<T, OsMcpError>;

/// Structured error taxonomy for the os-mcp-server control plane.
#[derive(Debug, thiserror::Error)]
pub enum OsMcpError {
    // -- SQL classification (DomGate) -------------------------------------
    /// A SQL query could not be tokenized or classified.
    #[error("sql classification error: {reason}")]
    Sql { reason: String },

    /// A SQL query was rejected by the Schema-Only firewall.
    #[error("query blocked by DomGate: {reason}")]
    Blocked { reason: String },

    // -- Firewall / consent -------------------------------------------------
    /// A firewall policy operation failed.
    #[error("firewall policy error: {reason}")]
    Firewall { reason: String },

    /// A consent grant could not be read, validated, or applied.
    #[error("consent error: {reason}")]
    Consent { reason: String },

    // -- Policy / authorization --------------------------------------------
    /// A polkit authorization check failed.
    #[error("policy error: {reason}")]
    Policy { reason: String },

    /// An operation was denied by the active policy.
    #[error("access denied: {message}")]
    AccessDenied { message: String },

    // -- Tools ---------------------------------------------------------------
    /// A tool invocation failed.
    #[error("tool error: {reason}")]
    Tool { reason: String },

    /// A tool was called with invalid or missing arguments.
    #[error("tool argument error: {reason}")]
    ToolArgument { reason: String },

    // -- MCP protocol ----------------------------------------------------------
    /// An MCP / JSON-RPC protocol error occurred.
    #[error("mcp protocol error: {reason}")]
    Mcp { reason: String },

    // -- Audit --------------------------------------------------------------------
    /// An audit event could not be recorded.
    #[error("audit error: {reason}")]
    Audit { reason: String },

    // -- Generic --------------------------------------------------------------------
    /// An I/O operation failed.
    #[error("io error: {message}")]
    Io { message: String },

    /// An external command could not be run, or exited non-zero.
    #[error("external command {program} {action} failed: {reason}")]
    ExternalCommand { program: String, action: String, reason: String },
}

impl OsMcpError {
    /// Construct an [`OsMcpError::Sql`] from a reason.
    pub fn sql(reason: impl Into<String>) -> Self {
        OsMcpError::Sql { reason: reason.into() }
    }

    /// Construct an [`OsMcpError::Blocked`] from a reason.
    pub fn blocked(reason: impl Into<String>) -> Self {
        OsMcpError::Blocked { reason: reason.into() }
    }

    /// Construct an [`OsMcpError::Firewall`] from a reason.
    pub fn firewall(reason: impl Into<String>) -> Self {
        OsMcpError::Firewall { reason: reason.into() }
    }

    /// Construct an [`OsMcpError::Consent`] from a reason.
    pub fn consent(reason: impl Into<String>) -> Self {
        OsMcpError::Consent { reason: reason.into() }
    }

    /// Construct an [`OsMcpError::Policy`] from a reason.
    pub fn policy(reason: impl Into<String>) -> Self {
        OsMcpError::Policy { reason: reason.into() }
    }

    /// Construct an [`OsMcpError::AccessDenied`] from a message.
    pub fn access_denied(message: impl Into<String>) -> Self {
        OsMcpError::AccessDenied { message: message.into() }
    }

    /// Construct an [`OsMcpError::Tool`] from a reason.
    pub fn tool(reason: impl Into<String>) -> Self {
        OsMcpError::Tool { reason: reason.into() }
    }

    /// Construct an [`OsMcpError::ToolArgument`] from a reason.
    pub fn tool_argument(reason: impl Into<String>) -> Self {
        OsMcpError::ToolArgument { reason: reason.into() }
    }

    /// Construct an [`OsMcpError::Mcp`] from a reason.
    pub fn mcp(reason: impl Into<String>) -> Self {
        OsMcpError::Mcp { reason: reason.into() }
    }

    /// Construct an [`OsMcpError::Audit`] from a reason.
    pub fn audit(reason: impl Into<String>) -> Self {
        OsMcpError::Audit { reason: reason.into() }
    }

    /// Construct an [`OsMcpError::Io`] from a message.
    pub fn io(message: impl Into<String>) -> Self {
        OsMcpError::Io { message: message.into() }
    }

    /// Construct an [`OsMcpError::ExternalCommand`] error.
    pub fn external(program: impl Into<String>, action: impl Into<String>, reason: impl Into<String>) -> Self {
        OsMcpError::ExternalCommand { program: program.into(), action: action.into(), reason: reason.into() }
    }
}