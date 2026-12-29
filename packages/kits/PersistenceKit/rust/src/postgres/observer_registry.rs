//! `ObserverRegistry`: the table-change subscriptions of one storage.

use super::*;

// ─────────────────────────────────────────────────────────────────────
// Observer registry (same shape as the SQLite backend).
// ─────────────────────────────────────────────────────────────────────

#[derive(Default)]
pub(super) struct ObserverRegistry {
    subs: Mutex<Vec<Subscription>>,
    all_tables: Mutex<BTreeMap<u64, Sender<TableChange>>>,
    next_all_id: AtomicU64,
    pub(super) blobs: crate::observer::BlobObserverHub,
}

struct Subscription {
    table: String,
    events: BTreeSet<StorageEvent>,
    tx: Sender<TableChange>,
}

impl ObserverRegistry {
    pub(super) fn observe(&self, table: &str, events: BTreeSet<StorageEvent>) -> Receiver<TableChange> {
        let (tx, rx) = channel();
        self.subs.lock().unwrap().push(Subscription {
            table: table.to_string(),
            events,
            tx,
        });
        rx
    }
    pub(super) fn observe_all(&self) -> (u64, Receiver<TableChange>) {
        let (tx, rx) = channel();
        let id = self.next_all_id.fetch_add(1, AtomicOrdering::Relaxed);
        self.all_tables.lock().unwrap().insert(id, tx);
        (id, rx)
    }

    /// Drop this subscription's sender to wake its blocking receiver on stop.
    pub(super) fn unsubscribe_all(&self, id: u64) {
        self.all_tables.lock().unwrap().remove(&id);
    }

    pub(super) fn emit(&self, change: &TableChange) {
        self.all_tables.lock().unwrap().retain(|_, tx| tx.send(change.clone()).is_ok());
        self.subs.lock().unwrap().retain(|s| {
            if s.table == change.table && s.events.contains(&change.event) {
                s.tx.send(change.clone()).is_ok()
            } else {
                true
            }
        });
    }
}
