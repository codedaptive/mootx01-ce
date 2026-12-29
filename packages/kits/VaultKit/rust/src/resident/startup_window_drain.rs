//! `ServiceInner::drain_startup_window`: the startup resync's drain of the
//! vault changes made while its import ran, before its export writes.

use std::collections::HashMap;
use std::time::SystemTime;

use super::service_inner::ServiceInner;
use super::snapshot_delta::SnapshotDelta;

impl ServiceInner {
    /// Read the vault's modification times once and apply what changed since
    /// `baseline` (the snapshot taken before the startup import read the
    /// vault): deletions are recorded as blocked, changed notes are imported
    /// with startup classification. Returns the snapshot read, the watcher's
    /// starting snapshot.
    ///
    /// The watcher is stopped during the startup resync, so the export's own
    /// drain sees nothing; without this drain the startup export would skip
    /// an edit made after the import's read, and no import would ever see it,
    /// since the watcher starts from this drain's snapshot.
    /// Startup classification decides each changed note with no baseline by
    /// `RestartDecision` (S-36) rather than as a plain vault edit, so, with a
    /// usable stamp, an edit to a note the estate also changed while the
    /// service was stopped is a recorded conflict. Notes that already have a baseline take the
    /// baseline check. An edit after this read and before the export's recheck
    /// is not seen here: the export skips that note and the next import decides
    /// it (BUG K-901).
    ///
    /// Swift twin: `VaultResidentService.drainStartupWindow(since:)`.
    pub(super) fn drain_startup_window(
        &self,
        baseline: HashMap<String, Option<SystemTime>>,
    ) -> HashMap<String, Option<SystemTime>> {
        let current = self.files.markdown_modification_times();
        let delta = SnapshotDelta::between(&baseline, &current);
        self.block_deletions(&delta.deleted);
        if !delta.changed.is_empty() {
            self.import_vault_to_estate(Some(delta.changed), true);
        }
        current
    }
}
