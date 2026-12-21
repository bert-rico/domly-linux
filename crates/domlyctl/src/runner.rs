//! Command-runner abstraction.
//!
//! domlyctl orchestrates external tools (sops, podman, nvidia-smi, systemctl,
//! btrfs). Those calls are isolated behind this trait so the control plane can
//! be exercised in tests without the real tools, and so the production code
//! path has a single, auditable place where process spawning happens.

use std::collections::BTreeMap;
use std::process::Command;

use crate::error::{DomlyError, Result};

/// The outcome of a single external command invocation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommandOutput {
    /// Standard output captured from the child process.
    pub stdout: String,
    /// Standard error captured from the child process.
    pub stderr: String,
    /// Exit status, or `None` if the process was killed by a signal.
    pub status: Option<i32>,
}

impl CommandOutput {
    /// Whether the command exited successfully (status 0).
    pub fn success(&self) -> bool {
        self.status == Some(0)
    }
}

/// Abstraction over external command execution.
///
/// The trait is object-safe so callers can hold a `Box<dyn CommandRunner>`.
pub trait CommandRunner: Send + Sync {
    /// Run `program` with `args`, injecting `env` into the child environment,
    /// and capture its output.
    fn run(&self, program: &str, args: &[String], env: &BTreeMap<String, String>) -> Result<CommandOutput>;
}

/// Production [`CommandRunner`] backed by [`std::process::Command`].
#[derive(Debug, Default)]
pub struct SystemCommandRunner;

impl CommandRunner for SystemCommandRunner {
    fn run(&self, program: &str, args: &[String], env: &BTreeMap<String, String>) -> Result<CommandOutput> {
        let mut command = Command::new(program);
        command.args(args);
        for (key, value) in env {
            command.env(key, value);
        }

        let output = command
            .output()
            .map_err(|source| DomlyError::ExternalCommand { program: program.to_string(), action: "spawn".to_string(), reason: source.to_string() })?;

        Ok(CommandOutput {
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
            status: output.status.code(),
        })
    }
}