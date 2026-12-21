//! The SOPS + age secret broker (ADR-003).
//!
//! - [`audit`] — append-only record of secret access (key names only).
//! - [`backend`] — the decryption abstraction and its SOPS implementation.
//! - [`broker`] — the high-level [`SecretStore`] that injects secrets into
//!   child processes.

pub mod audit;
pub mod backend;
pub mod broker;

pub use audit::{AuditEvent, AuditLog};
pub use backend::{SecretBackend, SopsBackend};
pub use broker::{SecretStore, DEFAULT_SECRET_FILE};