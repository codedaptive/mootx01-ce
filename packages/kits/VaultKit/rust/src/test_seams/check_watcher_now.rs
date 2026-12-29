//! `check_watcher_now`: one watcher poll on demand, for the integration tests.

use crate::resident::vault_watcher::VaultWatcher;

/// Run one poll of `watcher` now and deliver any delta to its `start`
/// handler, through `VaultWatcher::check_now`.
pub fn check_watcher_now(watcher: &VaultWatcher) {
    watcher.check_now();
}
