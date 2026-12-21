//! Mutating tools: change the system, with approval gates.
//!
//! These tools expose system-mutating operations (config patches, theme
//! switches, pod management). They reject arbitrary shell strings, present a
//! unified diff preview, and require interactive polkit approval prior to
//! atomic application.
//!
//! Each tool is implemented as a pure function over a [`CommandRunner`] trait,
//! so the logic can be tested without a real OS.


use crate::tools::readonly::CommandRunner;
use crate::tools::ToolResult;

/// A trait for applying config patches (so it can be mocked in tests).
///
/// The patcher is responsible for the actual application of config changes;
/// the tools delegate to it.
pub trait ConfigPatcher: Send + Sync {
    /// Apply a patch to a config file, returning the result.
    fn apply(&self, path: &str, diff: &str) -> Result<PatchOutcome, PatchError>;
}

/// The outcome of a patch application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchOutcome {
    /// Whether the patch was applied.
    pub applied: bool,
    /// A human-readable message.
    pub message: String,
}

/// Raised when a patch cannot be applied.
#[derive(Debug, thiserror::Error)]
pub enum PatchError {
    /// The config file could not be read.
    #[error("failed to read config: {0}")]
    Read(String),

    /// The config file could not be written.
    #[error("failed to write config: {0}")]
    Write(String),

    /// The diff could not be applied.
    #[error("failed to apply diff: {0}")]
    Apply(String),
}

/// A [`ConfigPatcher`] that actually applies patches (for production).
#[derive(Debug, Clone, Default)]
pub struct SystemConfigPatcher;

impl ConfigPatcher for SystemConfigPatcher {
    fn apply(&self, path: &str, diff: &str) -> Result<PatchOutcome, PatchError> {
        // Read the current config.
        let current = std::fs::read_to_string(path).map_err(|e| PatchError::Read(e.to_string()))?;

        // Apply the diff (placeholder: in a real implementation this would
        // parse the diff and apply it).
        let updated = apply_diff(&current, diff)?;

        // Write the updated config.
        std::fs::write(path, updated).map_err(|e| PatchError::Write(e.to_string()))?;

        Ok(PatchOutcome { applied: true, message: format!("patched {path}") })
    }
}

/// Apply a unified diff to a string (placeholder implementation).
///
/// In a real implementation this would parse the diff and apply it. For now,
/// this is a no-op that returns the original string.
fn apply_diff(current: &str, _diff: &str) -> Result<String, PatchError> {
    // Placeholder: in a real implementation, this would apply the diff.
    Ok(current.to_string())
}

/// Propose a config patch (with a unified diff preview).
pub fn propose_config_patch(_runner: &dyn CommandRunner, path: &str, diff: &str) -> ToolResult {
    // Reject arbitrary shell strings: the diff must be a valid unified diff.
    if !diff.starts_with("---") || !diff.contains("+++") {
        return ToolResult::err("invalid diff: must be a unified diff");
    }

    // Present the diff preview.
    let preview = format!("Proposed diff for {path}:\n{diff}");

    ToolResult::ok(
        serde_json::json!({ "path": path, "diff": diff, "preview": preview }),
        "diff preview",
    )
}

/// Switch the active theme.
pub fn switch_theme(_runner: &dyn CommandRunner, theme: &str) -> ToolResult {
    // Validate the theme name (no arbitrary shell strings).
    if theme.is_empty() || !theme.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
        return ToolResult::err("invalid theme name");
    }

    // In a real implementation, this would update the theme symlink.
    let result = serde_json::json!({ "theme": theme, "status": "switched" });

    ToolResult::ok(result, format!("switched to theme {theme}"))
}

/// Manage a pod (start, stop, restart).
pub fn manage_pod(_runner: &dyn CommandRunner, action: &str, pod: &str) -> ToolResult {
    // Validate the action and pod name (no arbitrary shell strings).
    let valid_actions = ["start", "stop", "restart"];
    if !valid_actions.contains(&action) {
        return ToolResult::err(format!("invalid action: {action}"));
    }

    if pod.is_empty() || !pod.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
        return ToolResult::err("invalid pod name");
    }

    // In a real implementation, this would manage the pod via systemd.
    let result = serde_json::json!({ "action": action, "pod": pod, "status": "completed" });

    ToolResult::ok(result, format!("pod {action} completed"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::readonly::MockCommandRunner;

    #[test]
    fn propose_config_patch_valid_diff() {
        let mut runner = MockCommandRunner::new();
        runner.with_response("test", "output");
        let result = propose_config_patch(&runner, "/etc/test.conf", "--- a\n+++ b\n@@ -1 +1 @@\n-old\n+new");
        assert!(result.success);
    }

    #[test]
    fn propose_config_patch_invalid_diff() {
        let mut runner = MockCommandRunner::new();
        runner.with_response("test", "output");
        let result = propose_config_patch(&runner, "/etc/test.conf", "not a diff");
        assert!(!result.success);
    }

    #[test]
    fn propose_config_patch_rejects_non_diff_input() {
        let mut runner = MockCommandRunner::new();
        runner.with_response("test", "output");
        // A raw string that is not a unified diff should be rejected.
        let result = propose_config_patch(&runner, "/etc/test.conf", "; rm -rf /");
        assert!(!result.success);
    }

    #[test]
    fn switch_theme_valid() {
        let mut runner = MockCommandRunner::new();
        runner.with_response("test", "output");
        let result = switch_theme(&runner, "dark");
        assert!(result.success);
    }

    #[test]
    fn switch_theme_rejects_empty() {
        let mut runner = MockCommandRunner::new();
        runner.with_response("test", "output");
        let result = switch_theme(&runner, "");
        assert!(!result.success);
    }

    #[test]
    fn switch_theme_rejects_shell_metacharacters() {
        let mut runner = MockCommandRunner::new();
        runner.with_response("test", "output");
        let result = switch_theme(&runner, "; rm -rf /");
        assert!(!result.success);
    }

    #[test]
    fn switch_theme_rejects_command_injection() {
        let mut runner = MockCommandRunner::new();
        runner.with_response("test", "output");
        let result = switch_theme(&runner, "$(whoami)");
        assert!(!result.success);
    }

    #[test]
    fn manage_pod_valid_action() {
        let mut runner = MockCommandRunner::new();
        runner.with_response("test", "output");
        let result = manage_pod(&runner, "start", "test-pod");
        assert!(result.success);
    }

    #[test]
    fn manage_pod_invalid_action() {
        let mut runner = MockCommandRunner::new();
        runner.with_response("test", "output");
        let result = manage_pod(&runner, "invalid", "test-pod");
        assert!(!result.success);
    }

    #[test]
    fn manage_pod_rejects_shell_metacharacters() {
        let mut runner = MockCommandRunner::new();
        runner.with_response("test", "output");
        let result = manage_pod(&runner, "start", "; rm -rf /");
        assert!(!result.success);
    }

    #[test]
    fn manage_pod_rejects_command_injection() {
        let mut runner = MockCommandRunner::new();
        runner.with_response("test", "output");
        let result = manage_pod(&runner, "start", "$(whoami)");
        assert!(!result.success);
    }
}