//! InMemoryObserver: the in-memory storage observer over the row and blob hubs.

use crate::error::StorageResult;
use crate::observer::{BlobChange, BlobObserverHub, ObserverHub, StorageEvent, StorageObserver, TableChange};
use std::collections::BTreeSet;
use std::sync::Arc;

// ----- StorageObserver -----

pub(super) struct InMemoryObserver {
    pub(super) hub: Arc<ObserverHub>,
    /// Blob change hub: delivers put/delete events to incremental replication
    /// sessions via `observe_blobs()`.
    pub(super) blob_hub: Arc<BlobObserverHub>,
}

impl StorageObserver for InMemoryObserver {
    fn observe(
        &self,
        table: &str,
        events: BTreeSet<StorageEvent>,
    ) -> StorageResult<std::sync::mpsc::Receiver<TableChange>> {
        Ok(self.hub.subscribe(table.to_string(), events))
    }

    fn observe_blobs(&self) -> std::sync::mpsc::Receiver<BlobChange> {
        self.blob_hub.subscribe()
    }
}
