//! StorageObserver: the change-notification trait and its disconnected defaults.

use super::{BlobChange, DirtyChainEvent, StorageEvent, TableChange};
use crate::error::StorageResult;
use std::collections::BTreeSet;
use std::sync::mpsc::{channel, Receiver};

pub trait StorageObserver: Send + Sync {
    /// Subscribe to changes on `table` for the listed events.
    /// Multiple observers on the same table coexist.
    fn observe(
        &self,
        table: &str,
        events: BTreeSet<StorageEvent>,
    ) -> StorageResult<Receiver<TableChange>>;

    /// Subscribe to blob put/delete events.
    ///
    /// SQLite, PostgreSQL and InMemory register the subscription before returning an
    /// unbounded channel. Each successful put or delete delivers a `BlobChange`:
    /// immediately outside a transaction, or in write order after the outer
    /// commit. A rollback or failed commit discards the affected changes.
    /// `NoOpObserver` and other observers that do not override this method
    /// return a disconnected (already-closed) receiver. Every persisted backend
    /// overrides it; none uses this default.
    fn observe_blobs(&self) -> Receiver<BlobChange> {
        // Default for observers without blob support; persisted backends override it.
        let (_tx, rx) = channel::<BlobChange>();
        rx
    }

    /// Subscribe to dirty-chain events from hash-on-write hooks.
    ///
    /// Default implementation returns a disconnected (already-closed)
/// receiver, so an observer without hash-on-write support needs no change. Observers
/// that support it override this to deliver live events.
    fn observe_dirty_chain(&self) -> Receiver<DirtyChainEvent> {
        let (_tx, rx) = channel::<DirtyChainEvent>();
        rx
    }
}
