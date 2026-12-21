//! The secret broker: in-memory injection with zero plaintext on disk.
//!
//! [`SecretStore`] is the high-level entry point. It holds a [`SecretBackend`]
//! (the crypto), a [`CommandRunner`] (the executor), and an [`AuditLog`] (the
//! record of access). The broker's job is to decrypt a secret file into memory,
//! expose the key **names**, and inject the values into a child process —
//! never touching disk with plaintext.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::error::{DomlyError, Result};
use crate::runner::{CommandOutput, CommandRunner};
use crate::secret::audit::AuditLog;
use crate::secret::backend::SecretBackend;

/// Default secret file looked for in the working directory.
pub const DEFAULT_SECRET_FILE: &str = ".sops.yaml";

/// The secret broker: decrypts secret files and injects them into child
/// processes, with an append-only audit trail.
pub struct SecretStore {
    backend: Box<dyn SecretBackend>,
    runner: Box<dyn CommandRunner>,
    audit: AuditLog,
    secret_path: PathBuf,
}

impl SecretStore {
    /// Construct a broker from a backend, a runner, and an audit-log path.
    pub fn new(backend: Box<dyn SecretBackend>, runner: Box<dyn CommandRunner>, audit_path: impl Into<PathBuf>) -> Self {
        SecretStore { backend, runner, audit: AuditLog::new(audit_path), secret_path: PathBuf::from(DEFAULT_SECRET_FILE) }
    }

    /// Construct a broker with an explicit secret-file path.
    pub fn with_secret_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.secret_path = path.into();
        self
    }

    /// The path of the secret file this broker reads.
    pub fn secret_path(&self) -> &Path {
        &self.secret_path
    }

    /// List the key names present in the secret store (names only, never values).
    pub fn list_keys(&self) -> Result<Vec<String>> {
        let map = self.backend.decrypt(&self.secret_path)?;
        let keys: Vec<String> = map.keys().cloned().collect();
        self.audit.record("list", &self.secret_path, &keys)?;
        Ok(keys)
    }

    /// Decrypt the store and return the key/value pairs in memory.
    ///
    /// The plaintext exists only for the lifetime of the returned map; it is
    /// never written to disk.
    pub fn decrypt(&self) -> Result<BTreeMap<String, String>> {
        let map = self.backend.decrypt(&self.secret_path)?;
        let keys: Vec<String> = map.keys().cloned().collect();
        self.audit.record("decrypt", &self.secret_path, &keys)?;
        Ok(map)
    }

    /// Run `command` with the store's secrets injected into its environment.
    ///
    /// `extra_env` entries (e.g. from the parent shell) are layered underneath;
    /// secret values take precedence. The child receives the secrets via
    /// environment variables only — never a `.env` file on disk.
    pub fn exec(&self, command: &[String], extra_env: &BTreeMap<String, String>) -> Result<CommandOutput> {
        if command.is_empty() {
            return Err(DomlyError::ExternalCommand { program: "empty".to_string(), action: "exec".to_string(), reason: "no command given".to_string() });
        }

        let secrets = self.backend.decrypt(&self.secret_path)?;
        let keys: Vec<String> = secrets.keys().cloned().collect();
        self.audit.record("exec", &self.secret_path, &keys)?;

        let mut env: BTreeMap<String, String> = extra_env.clone();
        for (key, value) in &secrets {
            env.insert(key.clone(), value.clone());
        }

        let program = command[0].clone();
        let args: Vec<String> = command[1..].to_vec();

        self.runner.run(&program, &args, &env)
    }
}