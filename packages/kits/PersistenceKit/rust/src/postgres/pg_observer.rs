//! `PgObserver`: the StorageObserver over the observer registry.

use super::*;

// ─────────────────────────────────────────────────────────────────────
// StorageObserver.
// ─────────────────────────────────────────────────────────────────────

pub(super) struct PgObserver {
    pub(super) observers: Arc<ObserverRegistry>,
}

impl StorageObserver for PgObserver {
    fn observe(
        &self,
        table: &str,
        events: BTreeSet<StorageEvent>,
    ) -> StorageResult<Receiver<TableChange>> {
        Ok(self.observers.observe(table, events))
    }

    fn observe_blobs(&self) -> Receiver<BlobChange> {
        self.observers.blobs.subscribe()
    }
}
