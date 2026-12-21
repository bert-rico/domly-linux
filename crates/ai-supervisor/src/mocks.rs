//! Test doubles for the ai-supervisor control plane.
//!
//! These mocks let the lifecycle and server logic be exercised without a real
//! `llama-server` binary, real processes, or real network I/O. They are always
//! compiled (not `#[cfg(test)]`) so integration tests in `tests/` can use
//! them too.
//!
//! The mocks are clearly labeled and do no real I/O beyond what the test
//! instructs; exposing them does not weaken any security invariant.

use std::sync::{Arc, Mutex};

use crate::lifecycle::{ProcessRunner, Result};

/// A single recorded invocation of a [`MockProcessRunner`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedCall {
    /// The program that was invoked.
    pub program: String,
    /// The arguments passed to the program.
    pub args: Vec<String>,
}

/// A [`ProcessRunner`] that records invocations and returns canned output.
///
/// Each call is appended to an internal log so tests can assert on the exact
/// program and args the supervisor passed to the executor.
#[derive(Debug, Clone, Default)]
pub struct MockProcessRunner {
    calls: Arc<Mutex<Vec<RecordedCall>>>,
    running: Arc<Mutex<bool>>,
    pid: Arc<Mutex<i32>>,
    health_response: Arc<Mutex<String>>,
    should_fail: Arc<Mutex<bool>>,
}

impl MockProcessRunner {
    /// Construct a runner with default values (pid 12345, not running).
    pub fn new() -> Self {
        Self {
            calls: Arc::new(Mutex::new(Vec::new())),
            running: Arc::new(Mutex::new(false)),
            pid: Arc::new(Mutex::new(12345)),
            health_response: Arc::new(Mutex::new(r#"{"status":"ok"}"#.to_string())),
            should_fail: Arc::new(Mutex::new(false)),
        }
    }

    /// Set whether the process is reported as running.
    pub fn set_running(&mut self, running: bool) {
        if let Ok(mut r) = self.running.lock() {
            *r = running;
        }
    }

    /// Set the PID returned by [`ProcessRunner::spawn`].
    pub fn set_pid(&mut self, pid: i32) {
        if let Ok(mut p) = self.pid.lock() {
            *p = pid;
        }
    }

    /// Set the health response body.
    pub fn set_health_response(&mut self, response: &str) {
        if let Ok(mut r) = self.health_response.lock() {
            *r = response.to_string();
        }
    }

    /// Set whether the runner should report failure.
    pub fn set_should_fail(&mut self, should_fail: bool) {
        if let Ok(mut f) = self.should_fail.lock() {
            *f = should_fail;
        }
    }

    /// The calls recorded so far, in order.
    pub fn calls(&self) -> Vec<RecordedCall> {
        if let Ok(calls) = self.calls.lock() {
            calls.clone()
        } else {
            Vec::new()
        }
    }

    /// The args of the most recent call, or an empty vec.
    pub fn last_args(&self) -> Vec<String> {
        if let Ok(calls) = self.calls.lock() {
            calls.last().map(|c| c.args.clone()).unwrap_or_default()
        } else {
            Vec::new()
        }
    }
}

impl ProcessRunner for MockProcessRunner {
    fn spawn(&self, program: &str, args: &[String]) -> Result<i32> {
        if let Ok(mut calls) = self.calls.lock() {
            calls.push(RecordedCall {
                program: program.to_string(),
                args: args.to_vec(),
            });
        }
        if let Ok(should_fail) = self.should_fail.lock() {
            if *should_fail {
                return Err(crate::lifecycle::LifecycleError::Spawn {
                    program: program.to_string(),
                    reason: "mock failure".to_string(),
                });
            }
        }
        // A successful spawn means the process is now running.
        if let Ok(mut running) = self.running.lock() {
            *running = true;
        }
        if let Ok(pid) = self.pid.lock() {
            Ok(*pid)
        } else {
            Ok(12345)
        }
    }

    fn is_running(&self, _pid: i32) -> bool {
        if let Ok(running) = self.running.lock() {
            *running
        } else {
            false
        }
    }

    fn terminate(&self, _pid: i32) -> Result<()> {
        if let Ok(mut running) = self.running.lock() {
            *running = false;
        }
        if let Ok(should_fail) = self.should_fail.lock() {
            if *should_fail {
                return Err(crate::lifecycle::LifecycleError::Terminate("mock failure".to_string()));
            }
        }
        Ok(())
    }

    fn health_check(&self, _url: &str) -> bool {
        if let Ok(should_fail) = self.should_fail.lock() {
            if *should_fail {
                return false;
            }
        }
        if let Ok(response) = self.health_response.lock() {
            response.contains("ok")
        } else {
            false
        }
    }
}