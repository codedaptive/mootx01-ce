//! `VAULT_POLL_INTERVAL`: the setting name a zero vault poll interval is
//! refused under.

/// The setting a zero watcher interval is refused under, by
/// `VaultWatcher::start` and by `VaultResidentService::start`.
pub(super) const VAULT_POLL_INTERVAL: &str = "vault poll interval";
