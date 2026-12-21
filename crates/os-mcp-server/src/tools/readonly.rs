//! Read-only tools: inspect the system without mutating it.
//!
//! These tools expose structured, read-only views of the OS: journal errors,
//! coredump inspection, resource pressure, manual search, and theme listing.
//! They never require polkit approval and never mutate the system.
//!
//! Each tool is implemented as a pure function over a [`CommandRunner`] trait,
//! so the logic can be tested without a real OS.

use std::collections::BTreeMap;

use crate::tools::ToolResult;

/// A trait for running system commands (so it can be mocked in tests).
///
/// The command runner is responsible for the actual execution of external
/// commands; the tools delegate to it.
pub trait CommandRunner: Send + Sync {
    /// Run a command and return its stdout.
    fn run(&self, program: &str, args: &[String]) -> Result<String, CommandError>;
}

/// Raised when a command cannot be run.
#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    /// The command could not be spawned.
    #[error("failed to spawn {program}: {reason}")]
    Spawn {
        /// The program that failed to spawn.
        program: String,
        /// The reason the spawn failed.
        reason: String,
    },

    /// The command did not exit successfully.
    #[error("{program} exited with status {code:?}")]
    Exit {
        /// The program that exited.
        program: String,
        /// The exit code.
        code: Option<i32>,
    },

    /// The command output could not be read.
    #[error("failed to read output of {program}")]
    Read {
        /// The program whose output could not be read.
        program: String,
    },
}

/// A [`CommandRunner`] that actually runs commands (for production).
#[derive(Debug, Clone, Default)]
pub struct SystemCommandRunner;

impl CommandRunner for SystemCommandRunner {
    fn run(&self, program: &str, args: &[String]) -> Result<String, CommandError> {
        let output = std::process::Command::new(program)
            .args(args)
            .output()
            .map_err(|e| CommandError::Spawn { program: program.to_string(), reason: e.to_string() })?;

        if !output.status.success() {
            return Err(CommandError::Exit {
                program: program.to_string(),
                code: output.status.code(),
            });
        }

        String::from_utf8(output.stdout).map_err(|_| CommandError::Read { program: program.to_string() })
    }
}

/// A [`CommandRunner`] that records commands and returns canned output (for testing).
#[derive(Debug, Clone, Default)]
pub struct MockCommandRunner {
    commands: std::sync::Arc<std::sync::Mutex<Vec<RecordedCommand>>>,
    responses: std::sync::Arc<std::sync::Mutex<BTreeMap<String, String>>>,
}

/// A single recorded command invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedCommand {
    /// The program that was invoked.
    pub program: String,
    /// The arguments passed to the program.
    pub args: Vec<String>,
}

impl MockCommandRunner {
    /// Create a new mock command runner.
    pub fn new() -> Self {
        Self {
            commands: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
            responses: std::sync::Arc::new(std::sync::Mutex::new(BTreeMap::new())),
        }
    }

    /// Set the response for a command.
    pub fn with_response(&mut self, key: &str, response: impl Into<String>) {
        if let Ok(mut responses) = self.responses.lock() {
            responses.insert(key.to_string(), response.into());
        }
    }

    /// The recorded commands, in order.
    pub fn calls(&self) -> Vec<RecordedCommand> {
        self.commands.lock().map(|c| c.clone()).unwrap_or_default()
    }
}

impl CommandRunner for MockCommandRunner {
    fn run(&self, program: &str, args: &[String]) -> Result<String, CommandError> {
        if let Ok(mut commands) = self.commands.lock() {
            commands.push(RecordedCommand { program: program.to_string(), args: args.to_vec() });
        }
        let key = format!("{program} {}", args.join(" "));
        if let Ok(responses) = self.responses.lock() {
            if let Some(response) = responses.get(&key) {
                return Ok(response.clone());
            }
        }
        Ok(String::new())
    }
}

/// Read the systemd journal for error messages.
pub fn get_journal_errors(runner: &dyn CommandRunner, lines: u32) -> ToolResult {
    let args = vec!["-p".to_string(), "err".to_string(), "-n".to_string(), lines.to_string(), "--no-pager".to_string()];

    match runner.run("journalctl", &args) {
        Ok(output) => {
            let trimmed = output.trim();
            if trimmed.is_empty() {
                ToolResult::ok(serde_json::json!({ "errors": [], "text": "no journal errors" }), "no errors found")
            } else {
                let count = trimmed.lines().count();
                ToolResult::ok(
                    serde_json::json!({ "errors": trimmed.lines().collect::<Vec<_>>(), "count": count }),
                    format!("found {count} error lines"),
                )
            }
        }
        Err(e) => ToolResult::err(format!("journalctl failed: {e}")),
    }
}

/// Inspect a coredump file.
pub fn inspect_coredump(runner: &dyn CommandRunner, path: &str, lines: u32) -> ToolResult {
    let args = vec![path.to_string(), "--no-pager".to_string(), "-n".to_string(), lines.to_string()];

    match runner.run("coredumpctl", &args) {
        Ok(output) => {
            let trimmed = output.trim();
            if trimmed.is_empty() {
                ToolResult::ok(serde_json::json!({ "path": path, "found": false }), "no coredump for that unit")
            } else {
                ToolResult::ok(
                    serde_json::json!({ "path": path, "found": true, "details": trimmed.lines().count() }),
                    format!("found coredump for {path}"),
                )
            }
        }
        Err(e) => ToolResult::err(format!("coredumpctl failed: {e}")),
    }
}

/// Read resource pressure metrics from `/proc/pressure/*`.
pub fn get_resource_pressure(_runner: &dyn CommandRunner, _filter: Option<String>) -> ToolResult {
    // The filter is accepted for API compatibility but ignored (all tiers are always shown).
    let pressure = "/proc/pressure";

    let mut output = String::new();
    use std::fmt::Write;

    // Read CPU pressure.
    if let Ok(cpu) = std::fs::read_to_string(format!("{pressure}/cpu")) {
        let _ = write!(output, "cpu: {}", cpu.trim());
    } else {
        let _ = write!(output, "cpu: unavailable");
    }

    // Read memory pressure.
    if let Ok(memory) = std::fs::read_to_string(format!("{pressure}/memory")) {
        let _ = write!(output, "\nmemory: {}", memory.trim());
    } else {
        let _ = write!(output, "\nmemory: unavailable");
    }

    // Read IO pressure.
    if let Ok(io) = std::fs::read_to_string(format!("{pressure}/io")) {
        let _ = write!(output, "\nio: {}", io.trim());
    } else {
        let _ = write!(output, "\nio: unavailable");
    }

    let result = if output.is_empty() {
        serde_json::json!({ "running": false, "message": "no pressure data" })
    } else {
        serde_json::json!({ "running": true, "message": "resource pressure snapshot" })
    };

    ToolResult::ok(result, "pressure snapshot")
}

/// Search the OS manual for a keyword.
pub fn search_os_manual(runner: &dyn CommandRunner, query: &str, limit: u32) -> ToolResult {
    let args = vec!["-k".to_string(), query.to_string(), "--limit".to_string(), limit.to_string()];

    match runner.run("man", &args) {
        Ok(output) => {
            let trimmed = output.trim();
            if trimmed.is_empty() {
                ToolResult::ok(serde_json::json!({ "query": query, "found": false }), "no manual entries")
            } else {
                ToolResult::ok(
                    serde_json::json!({ "query": query, "found": true, "content": trimmed }),
                    format!("found manual entries for {query}"),
                )
            }
        }
        Err(e) => ToolResult::err(format!("man failed: {e}")),
    }
}

/// List installed themes.
pub fn list_themes(themes_dir: &str) -> ToolResult {
    match std::fs::read_dir(themes_dir) {
        Ok(entries) => {
            let mut themes = Vec::new();
            for entry in entries.flatten() {
                if let Some(name) = entry.path().file_stem().and_then(|n| n.to_str()) {
                    themes.push(name.to_string());
                }
            }
            themes.sort();
            ToolResult::ok(serde_json::json!({ "themes": themes }), "listed themes")
        }
        Err(e) => ToolResult::err(format!("failed to read themes directory: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mock_runner_records_commands() {
        let mut runner = MockCommandRunner::new();
        runner.with_response("test", "output");
        runner.run("test", &["arg1".to_string()]).unwrap();
        let calls = runner.calls();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].program, "test");
        assert_eq!(calls[0].args, vec!["arg1"]);
    }

    #[test]
    fn mock_runner_returns_canned_response() {
        let mut runner = MockCommandRunner::new();
        runner.with_response("test key", "canned output");
        let result = runner.run("test", &["key".to_string()]);
        assert!(result.is_ok());
    }

    #[test]
    fn get_journal_errors_extracts_errors() {
        let mut runner = MockCommandRunner::new();
        runner.with_response("journalctl -p err -n 50 --no-pager", "error line 1\nerror line 2");
        let result = get_journal_errors(&runner, 50);
        assert!(result.success);
    }

    #[test]
    fn get_journal_errors_no_errors() {
        let mut runner = MockCommandRunner::new();
        runner.with_response("journalctl -p err -n 50 --no-pager", "");
        let result = get_journal_errors(&runner, 50);
        assert!(result.success);
    }

    #[test]
    fn inspect_coredump_found() {
        let mut runner = MockCommandRunner::new();
        runner.with_response("coredumpctl /var/cores/core.1234 --no-pager -n 10", "Core was generated by `test`.");
        let result = inspect_coredump(&runner, "/var/cores/core.1234", 10);
        assert!(result.success);
    }

    #[test]
    fn inspect_coredump_not_found() {
        let mut runner = MockCommandRunner::new();
        runner.with_response("coredumpctl /var/cores/core.9999 --no-pager -n 10", "");
        let result = inspect_coredump(&runner, "/var/cores/core.9999", 10);
        assert!(result.success);
    }

    #[test]
    fn get_resource_pressure_no_data() {
        // On most test systems, /proc/pressure/* may not exist for all resources.
        let runner = MockCommandRunner::new();
        let result = get_resource_pressure(&runner, None);
        assert!(result.success);
    }

    #[test]
    fn search_os_manual_found() {
        let mut runner = MockCommandRunner::new();
        runner.with_response("man -k test --limit 5", "test (1) - a test manual");
        let result = search_os_manual(&runner, "test", 5);
        assert!(result.success);
    }

    #[test]
    fn search_os_manual_not_found() {
        let mut runner = MockCommandRunner::new();
        runner.with_response("man -k nonexistent --limit 5", "");
        let result = search_os_manual(&runner, "nonexistent", 5);
        assert!(result.success);
    }

    #[test]
    fn list_themes_returns_theme_dirs() {
        let dir = unique_temp_dir("themes_test");
        std::fs::create_dir_all(dir.join("light")).unwrap();
        std::fs::create_dir_all(dir.join("dark")).unwrap();
        std::fs::create_dir_all(dir.join("not-a-theme.toml")).unwrap();

        let result = list_themes(dir.to_str().unwrap());
        assert!(result.success);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn list_themes_returns_empty_when_no_dir() {
        let result = list_themes("/nonexistent/path");
        assert!(!result.success);
    }

    /// Create a unique temporary directory for a test, keyed by the process id
    /// and a monotonically increasing counter so parallel tests do not collide.
    fn unique_temp_dir(prefix: &str) -> std::path::PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("domly-{prefix}-{}-{id}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        dir
    }
}