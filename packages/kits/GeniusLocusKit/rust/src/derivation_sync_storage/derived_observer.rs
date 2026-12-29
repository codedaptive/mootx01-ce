// derivation_sync_storage/derived_observer.rs — DerivedObserver, the authorizing observer over the base
// observer.

use super::{register_observer, FailureReporter, Inner, ObserverEntry, DERIVED_TABLES};
use persistence_kit::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Weak};

/// Authorizing observer over the base observer. Drawers and derived-table streams
/// share one process-wide driver thread, started on first registration and stopped
/// when no streams remain. Within a stream, upstream changes keep arrival order; each
/// tick then emits the retractions for changed sources and due retries after them, in
/// source-id order, so the two kinds are not ordered by arrival against each other.
/// A slow access check or reporter blocks other storages on the shared driver. A dropped consumer is
/// noticed on the next send, so its entry remains until then or until its owner drops.
/// A storage, access-check or reporter panic ends only its stream and disconnects
/// its consumer; abandonment reporting is attempted even after a tick panics.
/// The strong reporter can report abandoned sources after the owner drops; its
/// cleanup panic is contained too. Driver spawn failures reach `observe()` as a
/// storage backend error without leaving the registry marked as running.
pub(super) struct DerivedObserver { pub(super) base: Arc<dyn StorageObserver>, pub(super) owner: Weak<Inner>, pub(super) reporter: Arc<FailureReporter> }
impl StorageObserver for DerivedObserver {
    /// Registers drawers and derived-table streams with the panic-isolating shared
    /// driver, propagating base subscription and driver spawn errors to the caller.
    /// Other tables are observed directly through the base observer.
    fn observe(&self, table: &str, events: BTreeSet<StorageEvent>) -> StorageResult<Receiver<TableChange>> {
        if table != "drawers" && !DERIVED_TABLES.contains(&table) { return self.base.observe(table,events); }
        let upstream = self.base.observe(table,events)?;
        let sources = self.base.observe("drawers",[StorageEvent::Update,StorageEvent::Delete].into_iter().collect())?;
        let (tx,rx) = channel();
        register_observer(ObserverEntry { upstream, sources, tx, pending: BTreeMap::new(),
            table: table.to_string(), owner: self.owner.clone(), reporter: self.reporter.clone() })?;
        Ok(rx)
    }
    fn observe_blobs(&self) -> Receiver<BlobChange> { self.base.observe_blobs() }
    fn observe_dirty_chain(&self) -> Receiver<DirtyChainEvent> { self.base.observe_dirty_chain() }
}
