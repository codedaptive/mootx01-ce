//! `StorageObserver for SqliteObserver`.

use super::*;

impl StorageObserver for SqliteObserver {
    fn observe(
        &self,
        table: &str,
        events: BTreeSet<StorageEvent>,
    ) -> StorageResult<Receiver<TableChange>> {
        Ok(self.observers.observe(table, events))
    }

    /// Register a blob subscriber before returning its unbounded receiver.
    fn observe_blobs(&self) -> Receiver<BlobChange> {
        self.observers.blobs.subscribe()
    }
}
