//! `poll_watcher`: the watcher's undelivered poll, for the integration tests.

use crate::resident::snapshot_delta::SnapshotDelta;
use crate::resident::vault_watcher::VaultWatcher;

/// The delta since `watcher`'s last snapshot, delivering nothing, or `None`
/// while it is stopped, through `VaultWatcher::poll`.
pub fn poll_watcher(watcher: &VaultWatcher) -> Option<SnapshotDelta> {
    watcher.poll()
}
