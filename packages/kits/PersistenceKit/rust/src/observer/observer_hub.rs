//! ObserverHub: the channel multiplexer for row change notifications.

use super::{StorageEvent, TableChange};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;

/// Channel multiplexer used by InMemoryStorage. Maintains a list
/// of (table, events_filter, sender) tuples; `emit` fans out to
/// matching subscribers. Closed senders are pruned on next emit.
pub(crate) struct ObserverHub {
    subscribers: Mutex<Vec<Subscriber>>,
    all_tables: Mutex<BTreeMap<u64, Sender<TableChange>>>,
    next_all_id: AtomicU64,
}

struct Subscriber {
    table: String,
    events: BTreeSet<StorageEvent>,
    tx: Sender<TableChange>,
}

impl ObserverHub {
    pub fn new() -> Self {
        ObserverHub {
            subscribers: Mutex::new(Vec::new()),
            all_tables: Mutex::new(BTreeMap::new()),
            next_all_id: AtomicU64::new(0),
        }
    }

    pub fn subscribe(
        &self,
        table: impl Into<String>,
        events: BTreeSet<StorageEvent>,
    ) -> Receiver<TableChange> {
        let (tx, rx) = channel();
        let mut subs = self.subscribers.lock().unwrap();
        subs.push(Subscriber {
            table: table.into(),
            events,
            tx,
        });
        rx
    }

    pub(crate) fn subscribe_all(&self) -> (u64, Receiver<TableChange>) {
        let (tx, rx) = channel();
        let id = self.next_all_id.fetch_add(1, Ordering::Relaxed);
        self.all_tables.lock().unwrap().insert(id, tx);
        (id, rx)
    }

    /// Drop this subscription's sender to wake its blocking receiver on stop.
    pub(crate) fn unsubscribe_all(&self, id: u64) {
        self.all_tables.lock().unwrap().remove(&id);
    }

    pub fn emit(&self, change: TableChange) {
        self.all_tables.lock().unwrap().retain(|_, tx| tx.send(change.clone()).is_ok());
        let mut subs = self.subscribers.lock().unwrap();
        // Drop closed channels on each emit.
        let mut keep: Vec<bool> = Vec::with_capacity(subs.len());
        for sub in subs.iter() {
            if sub.table != change.table || !sub.events.contains(&change.event) {
                keep.push(true);
                continue;
            }
            // Try sending; if the receiver is gone, mark for removal.
            keep.push(sub.tx.send(change.clone()).is_ok());
        }
        // Compact in place by retaining only the live indices.
        let mut i = 0;
        subs.retain(|_| {
            let live = keep[i];
            i += 1;
            live
        });
    }
}
