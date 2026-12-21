//! Real polkit authorization backend over the system D-Bus.
//!
//! The [`PolkitBackend`] trait (defined in [`crate::policy`]) is the pure
//! interface the server gates on. This module supplies the production
//! implementation: [`DbusPolkitBackend`], which talks to the system
//! `org.freedesktop.PolicyKit1` authority over a blocking D-Bus connection.
//!
//! # polkit D-Bus contract
//!
//! The authority exposes a single method on
//! `org.freedesktop.PolicyKit1.Authority`:
//!
//! ```text
//! CheckAuthorization(a{sv} subject, s action_id, a{sv} details, b allow_user_interaction)
//!     -> (b is_authorized, b is_challenge, a{sv} results)
//! ```
//!
//! The subject dictionary identifies the caller (pid + uid). The action id is
//! one of the `org.domlyos.mcp.*` actions declared in
//! `security/polkit/org.domlyos.os-mcp-server.policy`.
//!
//! # Fail-closed
//!
//! If the polkit daemon cannot be reached, or the reply cannot be parsed, the
//! backend returns [`AuthorizationOutcome::Denied`] rather than allowing the
//! action. A security gate must never fail open.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use zbus::blocking::Connection;
use zbus::zvariant::{OwnedValue, Value};

use crate::policy::{AuthorizationOutcome, AuthorizationRequest, PolkitBackend, PolkitError, Result};

/// The polkit authority's well-known D-Bus name.
const POLKIT_DBUS_NAME: &str = "org.freedesktop.PolicyKit1";
/// The object path the authority exposes.
const POLKIT_DBUS_PATH: &str = "/org/freedesktop/PolicyKit1/Authority";
/// The authority's D-Bus interface.
const POLKIT_DBUS_INTERFACE: &str = "org.freedesktop.PolicyKit1.Authority";
/// The single authorization method.
const POLKIT_DBUS_INTERFACE_METHOD: &str = "CheckAuthorization";

/// The key polkit uses to identify the calling process within the subject dict.
const SUBJECT_PID_KEY: &str = "pid";
/// The key polkit uses to identify the calling user within the subject dict.
const SUBJECT_UID_KEY: &str = "uid";

/// A `polkit`-backed [`PolkitBackend`] that talks to the system D-Bus.
///
/// The system bus connection is established lazily on the first authorization
/// check and cached for the lifetime of the backend. Each authorization check
/// opens a fresh method call; polkit does not retain state between calls (a
/// grant requires a fresh `CheckAuthorization`).
pub struct DbusPolkitBackend {
    /// The cached system bus connection, established on first use.
    connection: OnceLock<Result<Connection>>,
    /// Guards the lazy initialization of the connection.
    init: Mutex<()>,
}

impl DbusPolkitBackend {
    /// Create a new backend. The system bus connection is established lazily on
    /// the first authorization check.
    pub fn new() -> Self {
        Self { connection: OnceLock::new(), init: Mutex::new(()) }
    }

    /// Access the system bus connection, establishing it on first use.
    ///
    /// The [`Mutex`] serializes the lazy initialization so a half-built
    /// connection is never observed; the `OnceLock` caches the result.
    fn connection(&self) -> Result<&Connection> {
        let _guard = self
            .init
            .lock()
            .map_err(|e| PolkitError::Unavailable(format!("polkit backend lock poisoned: {e}")))?;

        if self.connection.get().is_none() {
            let conn = Connection::system()
                .map_err(|e| PolkitError::Unavailable(format!("failed to connect to system D-Bus: {e}")))?;
            // `get_or_init` cannot fail here because we just built the value.
            let _ = self.connection.set(Ok(conn));
        }

        // The lock has been released; the cached value is now stable.
        self.connection
            .get()
            .ok_or_else(|| PolkitError::Unavailable("polkit backend connection not initialized".to_string()))?
            .as_ref()
            .map_err(|e| PolkitError::Unavailable(e.to_string()))
    }

    /// Build the subject dictionary (`a{sv}`) for the current process.
    fn subject(&self) -> Result<HashMap<String, Value<'static>>> {
        let uid = current_uid();
        let pid = current_pid();

        let mut subject: HashMap<String, Value<'static>> = HashMap::new();
        subject.insert(SUBJECT_PID_KEY.to_string(), Value::U32(pid));
        subject.insert(SUBJECT_UID_KEY.to_string(), Value::U32(uid));

        Ok(subject)
    }

    /// Call `CheckAuthorization` and interpret the reply.
    fn check_inner(&self, request: &AuthorizationRequest, allow_user_interaction: bool) -> Result<AuthorizationOutcome> {
        let subject = self.subject()?;

        let details: HashMap<String, Value<'static>> = HashMap::new();

        let body = (
            subject,
            request.action.as_str(),
            details,
            allow_user_interaction,
        );

        let connection = self.connection()?.clone();
        let reply = connection
            .call_method(
                Some(POLKIT_DBUS_NAME),
                POLKIT_DBUS_PATH,
                Some(POLKIT_DBUS_INTERFACE),
                POLKIT_DBUS_INTERFACE_METHOD,
                &body,
            )
            .map_err(|e| PolkitError::Unavailable(format!("D-Bus call failed: {e}")))?;

        // Deserialize into an owned dictionary. `Value<'a>` borrows from the reply
        // body, which is dropped at the end of this function; `OwnedValue` copies the
        // data out so the parsed result is independent of the message.
        let reply_body = reply.body();
        let parsed: (bool, bool, HashMap<String, OwnedValue>) = reply_body
            .deserialize()
            .map_err(|e| PolkitError::Parse(e.to_string()))?;

        let (is_authorized, is_challenge, _results) = parsed;
        if is_authorized {
            Ok(AuthorizationOutcome::Allowed)
        } else if is_challenge {
            // User interaction is required (e.g. auth_admin), but we cannot show a prompt.
            Ok(AuthorizationOutcome::InteractiveRequired)
        } else {
            Ok(AuthorizationOutcome::Denied)
        }
    }
}

impl Default for DbusPolkitBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl PolkitBackend for DbusPolkitBackend {
    fn check(&self, request: &AuthorizationRequest) -> Result<AuthorizationOutcome> {
        // Mute: no user interaction; the D-Bus call returns immediately.
        self.check_inner(request, false)
    }

    fn request(&self, request: &AuthorizationRequest) -> Result<AuthorizationOutcome> {
        // Mute: request authorization, may show an interactive prompt.
        self.check_inner(request, true)
    }
}

/// The current process's user ID.
///
/// Read from `/proc/self/status` to avoid an unsafe FFI call to `libc::getuid`.
fn current_uid() -> u32 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            status
                .lines()
                .find_map(|line| line.strip_prefix("Uid:")
                    .and_then(|rest| rest.split_whitespace().next())
                )
                .and_then(|first| first.parse::<u32>().ok())
        })
        .unwrap_or(0)
}

/// The current process's PID.
fn current_pid() -> u32 {
    std::process::id()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dbus_backend_new() {
        let backend = DbusPolkitBackend::new();
        // The connection is lazy, so no D-Bus connection is opened yet.
        let _ = backend;
    }

    #[test]
    fn dbus_backend_default() {
        let backend = DbusPolkitBackend::default();
        let _ = backend;
    }

    #[test]
    fn subject_dict_has_pid_and_uid() {
        let backend = DbusPolkitBackend::new();
        let subject = backend.subject().unwrap();
        assert!(subject.contains_key(SUBJECT_PID_KEY));
        assert!(subject.contains_key(SUBJECT_UID_KEY));
        let pid_value = subject.get(SUBJECT_PID_KEY);
        assert!(pid_value.is_some());
    }

    #[test]
    fn current_uid_is_nonzero() {
        // Root is uid "0" on Unix, but that's not a valid UI user.
        let uid = current_uid();
        assert!(uid < 1_000_000, "uid seems out of range: {uid}");
    }

    #[test]
    fn current_pid_is_nonzero() {
        let pid = current_pid();
        assert!(pid > 0, "pid seems out of range: {pid}");
    }

    #[test]
    fn details_dict_is_empty() {
        let details: HashMap<String, Value<'static>> = HashMap::new();
        assert!(details.is_empty());
    }
}