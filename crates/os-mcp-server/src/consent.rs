//! Time-bounded consent grants for raw data access.
//!
//! DomGate defaults to Schema-Only: metadata is always readable, but raw row
//! data requires an explicit consent grant. A [`ConsentGrant`] is a statement
//! that a named resource (a table or a file) may be read, until a given
//! instant. Grants are time-bounded by design (ADR-004: "the user grants
//! time-bounded table/file consent via polkit").
//!
//! The [`ConsentStore`] is the in-memory registry of active grants. It is
//! deliberately simple: a list of grants plus an expiry check. There is no
//! persistence — a grant lives only for the lifetime of the server process, so
//! a restart returns the system to Schema-Only.

use std::time::{SystemTime, UNIX_EPOCH};

/// A single time-bounded consent grant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsentGrant {
    /// The resource the grant applies to (a table name or file path).
    pub resource: String,
    /// Unix timestamp (seconds) when the grant was issued.
    pub granted_at: u64,
    /// Unix timestamp (seconds) when the grant expires; `None` means never.
    pub expires_at: Option<u64>,
    /// Who authorized the grant (the polkit identity, e.g. `uid:1000`).
    pub granted_by: String,
    /// A free-form reason shown in the polkit prompt.
    pub reason: String,
}

impl ConsentGrant {
    /// Create a new grant that is already expired (used in tests).
    pub fn expired(resource: impl Into<String>) -> Self {
        Self {
            resource: resource.into(),
            granted_at: 0,
            expires_at: Some(0),
            granted_by: String::new(),
            reason: String::new(),
        }
    }

    /// Create a grant that has already expired according to `now`.
    pub fn is_expired_at(&self, now: u64) -> bool {
        match self.expires_at {
            Some(expires_at) => now >= expires_at,
            None => false,
        }
    }

    /// Whether the grant is still active at `now`.
    pub fn is_active_at(&self, now: u64) -> bool {
        !self.is_expired_at(now)
    }

    /// Whether the grant has not yet expired.
    pub fn is_active(&self) -> bool {
        self.is_active_at(current_time())
    }
}

/// Current wall-clock time as a UNIX timestamp (seconds).
pub fn current_time() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or_default()
}

/// The in-memory registry of consent grants.
#[derive(Debug, Clone, Default)]
pub struct ConsentStore {
    grants: Vec<ConsentGrant>,
}

impl ConsentStore {
    /// Create an empty store.
    pub fn new() -> Self {
        Self { grants: Vec::new() }
    }

    /// Grant time-bounded consent for a resource.
    ///
    /// `duration_secs` is the lifetime of the grant; `None` means "until the
    /// server restarts".
    pub fn grant(&mut self, resource: impl Into<String>, duration_secs: Option<u64>, granted_by: impl Into<String>, reason: impl Into<String>) {
        let grant = ConsentGrant {
            resource: resource.into(),
            granted_at: current_time(),
            expires_at: duration_secs.map(|secs| current_time() + secs),
            granted_by: granted_by.into(),
            reason: reason.into(),
        };
        self.grants.push(grant);
    }

    /// Revoke all grants for a resource.
    pub fn revoke(&mut self, resource: &str) {
        self.grants.retain(|g| g.resource != resource);
    }

    /// Remove all expired grants; returns the number removed.
    pub fn prune_expired(&mut self) -> usize {
        let now = current_time();
        let before = self.grants.len();
        self.grants.retain(|g| g.is_active_at(now));
        before - self.grants.len()
    }

    /// Whether the store has any active grant for a resource.
    pub fn is_granted(&self, resource: &str) -> bool {
        let now = current_time();
        self.grants.iter().any(|g| g.resource == resource && g.is_active_at(now))
    }

    /// Whether any grant exists for a resource (even an expired one).
    pub fn has_grant_for(&self, resource: &str) -> bool {
        self.grants.iter().any(|g| g.resource == resource)
    }

    /// The active grants, in no particular order.
    pub fn active_grants(&self) -> Vec<ConsentGrant> {
        let now = current_time();
        self.grants.iter().filter(|g| g.is_active_at(now)).cloned().collect()
    }

    /// The number of active grants.
    pub fn active_count(&self) -> usize {
        let now = current_time();
        self.grants.iter().filter(|g| g.is_active_at(now)).count()
    }

    /// Whether the store has any active grants.
    pub fn is_empty(&self) -> bool {
        self.active_count() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_store_is_empty() {
        let store = ConsentStore::new();
        assert!(store.is_empty());
        assert_eq!(store.active_count(), 0);
    }

    #[test]
    fn grant_makes_resource_granted() {
        let mut store = ConsentStore::new();
        store.grant("users", Some(3600), "uid:1000", "test grant");
        assert!(store.is_granted("users"));
    }

    #[test]
    fn grant_with_no_expiry_is_never_expired() {
        let grant = ConsentGrant {
            resource: "users".to_string(),
            granted_at: current_time(),
            expires_at: None,
            granted_by: "uid:1000".to_string(),
            reason: "permanent".to_string(),
        };
        assert!(grant.is_active());
        assert!(grant.is_active_at(0)); // N.B. "0" is not a real timestamp.
    }

    #[test]
    fn grants_are_scoped_to_named_resource() {
        let mut store = ConsentStore::new();
        store.grant("users", Some(3600), "uid:1000", "test grant");
        // A grant for "users" does not consent to "orders".
        assert!(!store.is_granted("orders"));
    }

    #[test]
    fn expired_grant_is_not_granted() {
        let mut store = ConsentStore::new();
        // A grant whose expires_at is in the past.
        store.grants.push(ConsentGrant {
            resource: "users".to_string(),
            granted_at: 0,
            expires_at: Some(1),
            granted_by: "uid:1000".to_string(),
            reason: "test".to_string(),
        });
        assert!(!store.is_granted("users"));
        assert_eq!(store.active_count(), 0);
    }

    #[test]
    fn revoke_removes_grant() {
        let mut store = ConsentStore::new();
        store.grant("users", Some(3600), "uid:1000", "test grant");
        assert!(store.is_granted("users"));
        store.revoke("users");
        assert!(!store.is_granted("users"));
    }

    #[test]
    fn revoke_only_removes_matching_resource() {
        let mut store = ConsentStore::new();
        store.grant("users", Some(3600), "uid:1000", "test grant");
        store.grant("orders", Some(3600), "uid:1000", "test grant");
        store.revoke("users");
        assert!(!store.is_granted("users"));
        assert!(store.is_granted("orders"));
    }

    #[test]
    fn prune_expired_removes_only_expired() {
        let mut store = ConsentStore::new();
        // Active grant (far in the future).
        store.grants.push(ConsentGrant {
            resource: "users".to_string(),
            granted_at: current_time(),
            expires_at: Some(current_time() + 3600),
            granted_by: "uid:1000".to_string(),
            reason: "test".to_string(),
        });
        // Expired grant.
        store.grants.push(ConsentGrant {
            resource: "orders".to_string(),
            granted_at: 0,
            expires_at: Some(1),
            granted_by: "uid:1000".to_string(),
            reason: "test".to_string(),
        });
        let removed = store.prune_expired();
        assert_eq!(removed, 1);
        assert!(store.is_granted("users"));
        assert!(!store.has_grant_for("orders"));
    }

    #[test]
    fn active_grants_lists_only_active() {
        let mut store = ConsentStore::new();
        store.grants.push(ConsentGrant {
            resource: "users".to_string(),
            granted_at: current_time(),
            expires_at: Some(current_time() + 3600),
            granted_by: "uid:1000".to_string(),
            reason: "test".to_string(),
        });
        store.grants.push(ConsentGrant::expired("orders"));
        let active = store.active_grants();
        assert_eq!(active.len(), 1);
        assert_eq!(active[0].resource, "users");
    }

    #[test]
    fn is_empty_returns_true_when_no_active_grants() {
        let mut store = ConsentStore::new();
        assert!(store.is_empty());
        store.grants.push(ConsentGrant::expired("users"));
        assert!(store.is_empty()); // Expired grants don't count as active.
    }

    #[test]
    fn grant_expires_at_is_set_from_duration() {
        let mut store = ConsentStore::new();
        store.grant("users", Some(3600), "uid:1000", "test grant");
        let grant = &store.grants[0];
        assert!(grant.expires_at.is_some());
        let expires = grant.expires_at.unwrap();
        assert!(expires > grant.granted_at);
        assert!(expires > current_time());
    }
}