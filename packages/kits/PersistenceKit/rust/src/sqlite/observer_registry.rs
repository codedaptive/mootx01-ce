//! The observer registry: subscriptions and the change notifications they receive.

use super::*;

/// Row and blob changes share one transaction buffer to preserve write order.
pub(super) enum PendingNotification {
    Row(TableChange),
    Blob(BlobChange),
    /// An update nobody observed at its statement keeps only its rows' keys;
    /// delivery builds key-only changes if a subscriber exists by then (B-11).
    UpdatedKeys { table: String, keys: Vec<RowKey> },
}

#[derive(Default)]
pub(super) struct ObserverRegistry {
    subs: Mutex<Vec<Subscription>>,
    all_tables: Mutex<BTreeMap<u64, Sender<TableChange>>>,
    next_all_id: AtomicU64,
    pub(super) blobs: BlobObserverHub,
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

    pub(crate) fn observe_all(&self) -> (u64, Receiver<TableChange>) {
        let (tx, rx) = channel();
        let id = self.next_all_id.fetch_add(1, Ordering::Relaxed);
        self.all_tables.lock().unwrap().insert(id, tx);
        (id, rx)
    }

    /// Drop this subscription's sender to wake its blocking receiver on stop.
    pub(crate) fn unsubscribe_all(&self, id: u64) {
        self.all_tables.lock().unwrap().remove(&id);
    }

    /// Deliver a committed row or blob change to its subscribers.
    pub(super) fn emit_notification(&self, change: PendingNotification) {
        match change {
            PendingNotification::Row(change) => self.emit(&change),
            PendingNotification::Blob(change) => self.blobs.emit(change),
            PendingNotification::UpdatedKeys { table, keys } => {
                if !self.receives_update(&table) {
                    return;
                }
                for key in keys {
                    self.emit(&TableChange {
                        table: table.clone(),
                        event: StorageEvent::Update,
                        row_key: Some(key),
                        values: None,
                        hlc: None,
                        origin: ChangeOrigin::Local,
                        changed_columns: None,
                    });
                }
            }
        }
    }

    /// Whether any subscription would receive an update of `table`: an
    /// all-tables subscription, or one naming the table with the update event.
    pub(super) fn receives_update(&self, table: &str) -> bool {
        !self.all_tables.lock().unwrap().is_empty()
            || self.subs.lock().unwrap().iter()
                .any(|s| s.table == table && s.events.contains(&StorageEvent::Update))
    }

    fn emit(&self, change: &TableChange) {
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
