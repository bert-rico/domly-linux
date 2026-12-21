//! Command-runner abstraction.
//!
//! The supervisor orchestrates external tools (nvidia-smi, systemctl) to
//! manage VRAM and the backend lifecycle. Those calls are isolated behind this
//! trait so the control plane can be exercised in tests without the real
//! tools, and so the production code path has a single, auditable place where
//! process spawning happens.

use std::collections::BTreeMap;
use std::process::Command;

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
    fn run(&self, program: &str, args: &[String], env: &BTreeMap<String, String>) -> Result<CommandOutput, CommandError>;
}

/// Raised when a command cannot be run or exits non-zero.
#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    /// The command could not be spawned.
    #[error("failed to run {program}: {reason}")]
    Spawn { program: String, reason: String },

    /// The command exited with a non-zero status.
    #[error("{program} exited with status {status:?}")]
    NonZero { program: String, status: Option<i32> },

    /// The command's output was not valid UTF-8.
    #[error("{program} produced non-UTF-8 output")]
    NonUtf8 { program: String },
}

/// Production [`CommandRunner`] backed by [`std::process::Command`].
#[derive(Debug, Default)]
pub struct SystemCommandRunner;

impl CommandRunner for SystemCommandRunner {
    fn run(&self, program: &str, args: &[String], env: &BTreeMap<String, String>) -> Result<CommandOutput, CommandError> {
        let mut command = Command::new(program);
        command.args(args);
        for (key, value) in env {
            command.env(key, value);
        }

        let output = command
            .output()
            .map_err(|source| CommandError::Spawn {
                program: program.to_string(),
                reason: source.to_string(),
            })?;

        let stdout = String::from_utf8(output.stdout).map_err(|_| CommandError::NonUtf8 {
            program: program.to_string(),
        })?;
        let stderr = String::from_utf8(output.stderr).map_err(|_| CommandError::NonUtf8 {
            program: program.to_string(),
        })?;

        Ok(CommandOutput {
            stdout,
            stderr,
            status: output.status.code(),
        })
    }
}