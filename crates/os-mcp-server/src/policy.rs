//! polkit authorization for system mutations and raw data access.
//!
//! DomGate defaults to Schema-Only, but some operations require explicit user
//! consent via polkit (ADR-004):
//!
//! - **System mutations** (config patches, theme switches, pod management)
//!   require interactive polkit approval prior to atomic application.
//! - **Raw data access** (a SELECT that would return rows) requires a
//!   time-bounded consent grant recorded in the [`ConsentStore`].
//!
//! The [`AuthorizationPolicy`] is the pure policy engine: it decides, for a
//! given [`AuthorizationRequest`], whether the action is allowed, denied, or
//! requires an interactive prompt. The actual polkit check is delegated to a
//! [`PolkitBackend`] trait so the decision logic can be tested without a real
//! polkit daemon.


/// Raised when a polkit operation fails.
#[derive(Debug, thiserror::Error)]
pub enum PolkitError {
    /// The polkit daemon could not be reached.
    #[error("polkit daemon unreachable: {0}")]
    Unavailable(String),

    /// The polkit response could not be parsed.
    #[error("failed to parse polkit response: {0}")]
    Parse(String),
}

/// Result of a polkit operation.
pub type Result<T> = std::result::Result<T, PolkitError>;

/// A request for authorization to perform an action on a resource.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorizationRequest {
    /// The polkit action ID (e.g. `org.domlyos.mcp.config.patch`).
    pub action: String,
    /// The resource the action targets (e.g. a file path or table name).
    pub resource: String,
    /// A human-readable context string shown in the polkit prompt.
    pub context: String,
}

impl AuthorizationRequest {
    /// Create a new authorization request.
    pub fn new(action: impl Into<String>, resource: impl Into<String>, context: impl Into<String>) -> Self {
        Self { action: action.into(), resource: resource.into(), context: context.into() }
    }

    /// Whether the request targets a specific resource (non-empty).
    pub fn has_resource(&self) -> bool {
        !self.resource.is_empty()
    }
}

/// The outcome of an authorization check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthorizationOutcome {
    /// The action is allowed.
    Allowed,
    /// The action is denied.
    Denied,
    /// The action requires an interactive session (polkit prompt).
    InteractiveRequired,
}

impl AuthorizationOutcome {
    /// Whether the outcome allows the action.
    pub fn is_allowed(&self) -> bool {
        matches!(self, Self::Allowed)
    }

    /// Whether the outcome denies the action.
    pub fn is_denied(&self) -> bool {
        matches!(self, Self::Denied)
    }

    /// Whether the outcome requires an interactive prompt.
    pub fn is_interactive_required(&self) -> bool {
        matches!(self, Self::InteractiveRequired)
    }
}

/// A trait for the polkit backend (so it can be mocked in tests).
///
/// The backend is responsible for the actual polkit check; the
/// [`AuthorizationPolicy`] delegates to it.
pub trait PolkitBackend: Send + Sync {
    /// Check whether the action is allowed without an interactive prompt.
    fn check(&self, request: &AuthorizationRequest) -> Result<AuthorizationOutcome>;

    /// Request authorization for the action (may show an interactive prompt).
    fn request(&self, request: &AuthorizationRequest) -> Result<AuthorizationOutcome>;
}

/// The authorization policy: decides whether an action is allowed.
#[derive(Debug, Clone, Default)]
pub struct AuthorizationPolicy {
    /// The set of actions that are always allowed (no prompt).
    always_allowed: Vec<String>,
    /// The set of actions that are always denied.
    always_denied: Vec<String>,
    /// The set of actions that require an interactive prompt.
    requires_prompt: Vec<String>,
}

impl AuthorizationPolicy {
    /// Create an empty policy.
    pub fn new() -> Self {
        Self { always_allowed: Vec::new(), always_denied: Vec::new(), requires_prompt: Vec::new() }
    }

    /// Add an action to the always-allowed set.
    pub fn allow(&mut self, action: impl Into<String>) {
        let action = action.into();
        if !self.always_allowed.contains(&action) {
            self.always_allowed.push(action);
        }
    }

    /// Add an action to the always-denied set.
    pub fn deny(&mut self, action: impl Into<String>) {
        let action = action.into();
        if !self.always_denied.contains(&action) {
            self.always_denied.push(action);
        }
    }

    /// Add an action to the requires-prompt set.
    pub fn require_prompt(&mut self, action: impl Into<String>) {
        let action = action.into();
        if !self.requires_prompt.contains(&action) {
            self.requires_prompt.push(action);
        }
    }

    /// Remove an action from all sets.
    pub fn clear(&mut self, action: &str) {
        self.always_allowed.retain(|a| a != action);
        self.always_denied.retain(|a| a != action);
        self.requires_prompt.retain(|a| a != action);
    }

    /// Whether the policy has any rules at all.
    pub fn is_empty(&self) -> bool {
        self.always_allowed.is_empty() && self.always_denied.is_empty() && self.requires_prompt.is_empty()
    }

    /// Decision for a request, without consulting the backend.
    pub fn decide(&self, request: &AuthorizationRequest) -> AuthorizationOutcome {
        // An explicit deny overrides any allow.
        if self.always_denied.contains(&request.action) {
            return AuthorizationOutcome::Denied;
        }

        // An explicit allow is immediate.
        if self.always_allowed.contains(&request.action) {
            return AuthorizationOutcome::Allowed;
        }

        // An action that requires a prompt is interactive.
        if self.requires_prompt.contains(&request.action) {
            return AuthorizationOutcome::InteractiveRequired;
        }

        // By default, an unlisted action requires approval.
        AuthorizationOutcome::InteractiveRequired
    }

    /// Check whether the policy requires a prompt for an action.
    pub fn requires_prompt_for(&self, action: &str) -> bool {
        self.requires_prompt.iter().any(|a| a == action)
    }

    /// Whether the action is in the allow set.
    pub fn is_allowed(&self, action: &str) -> bool {
        self.always_allowed.iter().any(|a| a == action)
    }

    /// Whether the action is in the deny set.
    pub fn is_denied(&self, action: &str) -> bool {
        self.always_denied.iter().any(|a| a == action)
    }
}

/// A [`PolkitBackend`] that always allows (for testing).
#[derive(Debug, Clone, Default)]
pub struct AllowAllBackend;

impl PolkitBackend for AllowAllBackend {
    fn check(&self, _request: &AuthorizationRequest) -> Result<AuthorizationOutcome> {
        Ok(AuthorizationOutcome::Allowed)
    }

    fn request(&self, _request: &AuthorizationRequest) -> Result<AuthorizationOutcome> {
        Ok(AuthorizationOutcome::Allowed)
    }
}

/// A [`PolkitBackend`] that always denies (for testing).
#[derive(Debug, Clone, Default)]
pub struct DenyAllBackend;

impl PolkitBackend for DenyAllBackend {
    fn check(&self, _request: &AuthorizationRequest) -> Result<AuthorizationOutcome> {
        Ok(AuthorizationOutcome::Denied)
    }

    fn request(&self, _request: &AuthorizationRequest) -> Result<AuthorizationOutcome> {
        Ok(AuthorizationOutcome::Denied)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_policy_denies_by_default() {
        let policy = AuthorizationPolicy::new();
        let request = AuthorizationRequest::new("org.domlyos.mcp.test", "test-resource", "test context");
        // An empty policy defaults to requiring approval.
        assert_eq!(policy.decide(&request), AuthorizationOutcome::InteractiveRequired);
    }

    #[test]
    fn explicit_allow_overrides_nothing() {
        let mut policy = AuthorizationPolicy::new();
        let request = AuthorizationRequest::new("org.domlyos.mcp.test", "test-resource", "test context");
        policy.allow("org.domlyos.mcp.test");
        assert_eq!(policy.decide(&request), AuthorizationOutcome::Allowed);
    }

    #[test]
    fn explicit_deny_overrides_allow() {
        let mut policy = AuthorizationPolicy::new();
        let request = AuthorizationRequest::new("org.domlyos.mcp.test", "test-resource", "test context");
        policy.allow("org.domlyos.mcp.test");
        policy.deny("org.domlyos.mcp.test");
        // Deny wins.
        assert_eq!(policy.decide(&request), AuthorizationOutcome::Denied);
    }

    #[test]
    fn requires_prompt_action() {
        let mut policy = AuthorizationPolicy::new();
        policy.require_prompt("org.domlyos.mcp.data.read");
        let request = AuthorizationRequest::new("org.domlyos.mcp.data.read", "users", "test context");
        assert_eq!(policy.decide(&request), AuthorizationOutcome::InteractiveRequired);
    }

    #[test]
    fn unlisted_action_requires_prompt() {
        let policy = AuthorizationPolicy::new();
        let request = AuthorizationRequest::new("org.domlyos.mcp.unlisted", "test-resource", "test context");
        // An unlisted action requires approval by default.
        assert_eq!(policy.decide(&request), AuthorizationOutcome::InteractiveRequired);
    }

    #[test]
    fn policy_allows_listed_action() {
        let mut policy = AuthorizationPolicy::new();
        policy.allow("org.domlyos.mcp.test");
        assert!(policy.is_allowed("org.domlyos.mcp.test"));
    }

    #[test]
    fn policy_denies_listed_action() {
        let mut policy = AuthorizationPolicy::new();
        policy.deny("org.domlyos.mcp.test");
        assert!(policy.is_denied("org.domlyos.mcp.test"));
    }

    #[test]
    fn clear_removes_action() {
        let mut policy = AuthorizationPolicy::new();
        policy.allow("org.domlyos.mcp.test");
        policy.deny("org.domlyos.mcp.test");
        policy.require_prompt("org.domlyos.mcp.test");
        policy.clear("org.domlyos.mcp.test");
        assert!(!policy.is_allowed("org.domlyos.mcp.test"));
        assert!(!policy.is_denied("org.domlyos.mcp.test"));
        assert!(!policy.requires_prompt_for("org.domlyos.mcp.test"));
    }

    #[test]
    fn allow_all_backend_allows() {
        let backend = AllowAllBackend;
        let request = AuthorizationRequest::new("org.domlyos.mcp.test", "test-resource", "test context");
        assert_eq!(backend.check(&request).unwrap(), AuthorizationOutcome::Allowed);
    }

    #[test]
    fn deny_all_backend_denies() {
        let backend = DenyAllBackend;
        let request = AuthorizationRequest::new("org.domlyos.mcp.test", "test-resource", "test context");
        assert_eq!(backend.check(&request).unwrap(), AuthorizationOutcome::Denied);
    }

    #[test]
    fn request_has_resource() {
        let request = AuthorizationRequest::new("org.domlyos.mcp.test", "users", "test context");
        assert!(request.has_resource());
    }

    #[test]
    fn request_without_resource() {
        let request = AuthorizationRequest::new("org.domlyos.mcp.test", "", "test context");
        assert!(!request.has_resource());
    }
}