//! The Obsidian family's fixed strings: its sidecar names and the reason codes
//! the coordinator answers, as Swift's CommunityObsidianCoordinator spells them.

/// The vault authorization sidecar in the layout directory.
pub(super) const AUTHORIZATION_FILE: &str = "obsidian-authorization.json";

/// The sync state sidecar in the layout directory.
pub(super) const STATE_FILE: &str = "obsidian-state.json";

/// No vault authorization for this estate, or one that cannot be used.
pub(super) const AUTHORIZATION_MISSING: &str = "vault-authorization-missing";

/// The vault folder cannot be reached, or the service could not start on it.
pub(super) const ACCESS_REVOKED: &str = "vault-access-revoked";

/// The sync service failed to start or restart.
pub(super) const UNEXPECTED_FAILURE: &str = "unexpected-failure";

/// A retry with no retryable interruption to recover from.
pub(super) const NOT_RETRYABLE: &str = "sync-not-retryable";

#[cfg(test)] #[path = "obsidian_constants_tests.rs"] mod tests;
