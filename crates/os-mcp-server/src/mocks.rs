//! Test doubles for the os-mcp-server.
//!
//! These mocks let the tool and server logic be exercised without a real OS,
//! real processes, or real network I/O. They are always compiled (not
//! `#[cfg(test)]`) so integration tests in `tests/` can use them too.
//!
//! The mocks are clearly labeled and do no real I/O beyond what the test
//! instructs; exposing them does not weaken any security invariant.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use crate::tools::readonly::{CommandError, CommandRunner};

/// A single recorded invocation of a [`MockCommandRunner`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedCommand {
    /// The program that was invoked.
    pub program: String,
    /// The arguments passed to the program.
    pub args: Vec<String>,
}

/// A [`CommandRunner`] that records invocations and returns canned output.
///
/// Each call is appended to an internal log so tests can assert on the exact
/// program and args the tool passed to the executor.
#[derive(Debug, Clone, Default)]
pub struct MockCommandRunner {
    calls: Arc<Mutex<Vec<RecordedCommand>>>,
    responses: Arc<Mutex<BTreeMap<String, String>>>,
    should_fail: Arc<Mutex<bool>>,
}

impl MockCommandRunner {
    /// Construct a runner with default values (not failing).
    pub fn new() -> Self {
        Self {
            calls: Arc::new(Mutex::new(Vec::new())),
            responses: Arc::new(Mutex::new(BTreeMap::new())),
            should_fail: Arc::new(Mutex::new(false)),
        }
    }

    /// Set the response for a command.
    pub fn with_response(&mut self, key: &str, response: impl Into<String>) {
        if let Ok(mut responses) = self.responses.lock() {
            responses.insert(key.to_string(), response.into());
        }
    }

    /// Set whether the runner should report failure.
    pub fn set_should_fail(&mut self, should_fail: bool) {
        if let Ok(mut f) = self.should_fail.lock() {
            *f = should_fail;
        }
    }

    /// The calls recorded so far, in order.
    pub fn calls(&self) -> Vec<RecordedCommand> {
        self.calls.lock().map(|c| c.clone()).unwrap_or_default()
    }

    /// The args of the most recent call, or an empty vec.
    pub fn last_args(&self) -> Vec<String> {
        self.calls.lock().map(|c| c.last().map(|c| c.args.clone()).unwrap_or_default()).unwrap_or_default()
    }
}

impl CommandRunner for MockCommandRunner {
    fn run(&self, program: &str, args: &[String]) -> Result<String, CommandError> {
        if let Ok(mut calls) = self.calls.lock() {
            calls.push(RecordedCommand { program: program.to_string(), args: args.to_vec() });
        }
        if let Ok(should_fail) = self.should_fail.lock() {
            if *should_fail {
                return Err(CommandError::Spawn { program: program.to_string(), reason: "mock failure".to_string() });
            }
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
    fn mock_runner_returns_empty_by_default() {
        let runner = MockCommandRunner::new();
        let result = runner.run("test", &[]);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "");
    }

    #[test]
    fn mock_runner_can_fail() {
        let mut runner = MockCommandRunner::new();
        runner.set_should_fail(true);
        let result = runner.run("test", &[]);
        assert!(result.is_err());
    }

    #[test]
    fn mock_runner_last_args() {
        let runner = MockCommandRunner::new();
        runner.run("test", &["a".to_string(), "b".to_string()]);
        assert_eq!(runner.last_args(), vec!["a", "b"]);
    }
}