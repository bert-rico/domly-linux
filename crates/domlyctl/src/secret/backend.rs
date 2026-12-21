//! Secret backend abstraction.
//!
//! A [`SecretBackend`] turns an encrypted secret file into an in-memory
//! key/value map. The trait is the seam between the broker (which decides
//! *which* keys to inject) and the crypto (which decides *how* to decrypt).
//!
//! The production backend shells out to `sops` so the trusted crypto stays in
//! the audited, upstream tool; domlyctl only orchestrates. Tests inject a
//! [`MockBackend`] that returns fixed values, so the broker's invariants
//! (no plaintext on disk, key names only in the audit log) can be verified
//! without any real crypto.

use std::collections::BTreeMap;
use std::path::Path;

use crate::error::{DomlyError, Result};
use crate::runner::CommandRunner;

/// Abstraction over an encrypted secret store.
///
/// Implementations must never write decrypted material to disk; the plaintext
/// exists only for the lifetime of the returned map.
pub trait SecretBackend: Send + Sync {
    /// Decrypt the store at `path` into an in-memory key/value map.
    fn decrypt(&self, path: &Path) -> Result<BTreeMap<String, String>>;
}

/// Production [`SecretBackend`] backed by the `sops` CLI.
///
/// `sops decrypt` emits the plaintext in the source format; this backend
/// captures it in memory and parses it into a flat map. The plaintext never
/// touches disk — it lives only in the returned map.
pub struct SopsBackend {
    runner: Box<dyn CommandRunner>,
}

impl SopsBackend {
    /// Construct a backend that runs `sops` through `runner`.
    pub fn new(runner: Box<dyn CommandRunner>) -> Self {
        SopsBackend { runner }
    }
}

impl SecretBackend for SopsBackend {
    fn decrypt(&self, path: &Path) -> Result<BTreeMap<String, String>> {
        let output = self
            .runner
            .run("sops", &["decrypt".into(), path.display().to_string()], &BTreeMap::new())
            .map_err(|e| DomlyError::SecretBackend { path: path.display().to_string(), reason: e.to_string() })?;

        if !output.success() {
            return Err(DomlyError::SecretBackend { path: path.display().to_string(), reason: output.stderr });
        }

        parse_key_value(&output.stdout, path)
    }
}

/// Parse a flat `KEY=VALUE` or JSON document into a key/value map.
///
/// This supports the two shapes sops most commonly wraps secret material in:
/// a JSON object, or a dotenv-style `KEY=VALUE` listing.
fn parse_key_value(content: &str, path: &Path) -> Result<BTreeMap<String, String>> {
    let trimmed = content.trim();
    if trimmed.is_empty() {
        return Ok(BTreeMap::new());
    }

    // Try JSON first (sops often wraps structured secrets).
    if trimmed.starts_with('{') {
        let value: serde_json::Value = serde_json::from_str(trimmed)
            .map_err(|e| DomlyError::SecretBackend { path: path.display().to_string(), reason: e.to_string() })?;
        let mut map = BTreeMap::new();
        if let serde_json::Value::Object(obj) = value {
            for (key, val) in obj {
                if let Some(text) = val.as_str() {
                    map.insert(key, text.to_string());
                } else {
                    map.insert(key, val.to_string());
                }
            }
        }
        return Ok(map);
    }

    // Otherwise treat it as a dotenv-style KEY=VALUE listing.
    let mut map = BTreeMap::new();
    for line in trimmed.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            let key = key.trim().to_string();
            let value = value.trim().trim_matches('"').trim_matches('\'').to_string();
            if !key.is_empty() {
                map.insert(key, value);
            }
        }
    }
    Ok(map)
}