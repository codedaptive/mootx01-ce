//! `watcher_over`: a vault watcher over an in-memory vault.

use super::memory_vault::MemoryVault;
use crate::resident::vault_watcher::VaultWatcher;

/// A `VaultWatcher` polling `vault` every `poll_interval_seconds`, through
/// `VaultWatcher::with_files`.
pub fn watcher_over(vault: &MemoryVault, poll_interval_seconds: u64) -> VaultWatcher {
    VaultWatcher::with_files(vault.0.clone(), poll_interval_seconds)
}
