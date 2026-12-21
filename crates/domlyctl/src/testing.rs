//! Test doubles for the domlyctl control plane.
//!
//! These mocks let the broker, compiler, and orchestrator be exercised without
//! real crypto, real processes, or a real OS. They are always compiled (not
//! `#[cfg(test)]`) so integration tests in `tests/` can use them too.
//!
//! The mocks are clearly labeled and do no real I/O beyond what the test
//! instructs; exposing them does not weaken any security invariant.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use crate::error::Result;
use crate::runner::{CommandOutput, CommandRunner};
use crate::secret::backend::SecretBackend;

/// A [`SecretBackend`] that returns a fixed set of key/value pairs.
///
/// Records the paths it was asked to decrypt so tests can assert on access.
#[derive(Debug, Clone)]
pub struct MockSecretBackend {
    values: BTreeMap<String, String>,
    accessed: Arc<Mutex<Vec<String>>>,
}

impl MockSecretBackend {
    /// Construct a backend that returns `values` for any path.
    pub fn new(values: BTreeMap<String, String>) -> Self {
        MockSecretBackend { values, accessed: Arc::new(Mutex::new(Vec::new())) }
    }

    /// The paths this backend was asked to decrypt, in order.
    pub fn accessed(&self) -> Vec<String> {
        self.accessed.lock().map(|a| a.clone()).unwrap_or_default()
    }
}

impl SecretBackend for MockSecretBackend {
    fn decrypt(&self, path: &Path) -> Result<BTreeMap<String, String>> {
        if let Ok(mut accessed) = self.accessed.lock() {
            accessed.push(path.display().to_string());
        }
        Ok(self.values.clone())
    }
}

/// A single recorded invocation of a [`MockCommandRunner`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedCall {
    /// The program that was invoked.
    pub program: String,
    /// The arguments passed to the program.
    pub args: Vec<String>,
    /// The environment the program was invoked with.
    pub env: BTreeMap<String, String>,
}

/// A [`CommandRunner`] that records invocations and returns canned output.
///
/// Each call is appended to an internal log so tests can assert on the exact
/// program, args, and environment the broker passed to the executor.
#[derive(Debug, Clone, Default)]
pub struct MockCommandRunner {
    calls: Arc<Mutex<Vec<RecordedCall>>>,
    output: Arc<Mutex<Option<CommandOutput>>>,
}

impl MockCommandRunner {
    /// Construct a runner that returns `output` for every call.
    pub fn with_output(output: CommandOutput) -> Self {
        MockCommandRunner { calls: Arc::new(Mutex::new(Vec::new())), output: Arc::new(Mutex::new(Some(output))) }
    }

    /// Construct a runner that returns a successful, empty output.
    pub fn successful() -> Self {
        MockCommandRunner::with_output(CommandOutput { stdout: String::new(), stderr: String::new(), status: Some(0) })
    }

    /// The calls recorded so far, in order.
    pub fn calls(&self) -> Vec<RecordedCall> {
        self.calls.lock().map(|c| c.clone()).unwrap_or_default()
    }

    /// The environment of the most recent call, or an empty map.
    pub fn last_env(&self) -> BTreeMap<String, String> {
        if let Ok(calls) = self.calls.lock() {
            calls.last().map(|call| call.env.clone()).unwrap_or_default()
        } else {
            BTreeMap::new()
        }
    }
}

impl CommandRunner for MockCommandRunner {
    fn run(&self, program: &str, args: &[String], env: &BTreeMap<String, String>) -> Result<CommandOutput> {
        if let Ok(mut calls) = self.calls.lock() {
            calls.push(RecordedCall { program: program.to_string(), args: args.to_vec(), env: env.clone() });
        }
        if let Ok(output) = self.output.lock() {
            output.clone().map(Ok).unwrap_or_else(|| Ok(CommandOutput::default()))
        } else {
            Ok(CommandOutput::default())
        }
    }
}

/// A [`CommandRunner`] that returns per-program canned output.
///
/// Unlike [`MockCommandRunner`], this mock can express different responses for
/// different programs, which is necessary for tests that need to verify
/// per-command behavior (e.g., "GPU is not claimed" requires `test -f` to
/// return non-zero while `cat` returns meminfo text).
#[derive(Debug, Clone, Default)]
pub struct ScriptedCommandRunner {
    calls: Arc<Mutex<Vec<RecordedCall>>>,
    responses: Arc<Mutex<BTreeMap<String, CommandOutput>>>,
}

impl ScriptedCommandRunner {
    /// Construct a runner that returns the given responses.
    ///
    /// The map keys are program names (e.g., "cat", "systemctl", "test").
    pub fn new(responses: BTreeMap<String, CommandOutput>) -> Self {
        ScriptedCommandRunner { calls: Arc::new(Mutex::new(Vec::new())), responses: Arc::new(Mutex::new(responses)) }
    }

    /// The calls recorded so far, in order.
    pub fn calls(&self) -> Vec<RecordedCall> {
        self.calls.lock().map(|c| c.clone()).unwrap_or_default()
    }
}

impl CommandRunner for ScriptedCommandRunner {
    fn run(&self, program: &str, args: &[String], env: &BTreeMap<String, String>) -> Result<CommandOutput> {
        if let Ok(mut calls) = self.calls.lock() {
            calls.push(RecordedCall { program: program.to_string(), args: args.to_vec(), env: env.clone() });
        }
        if let Ok(responses) = self.responses.lock() {
            Ok(responses.get(program).cloned().unwrap_or_default())
        } else {
            Ok(CommandOutput::default())
        }
    }
}