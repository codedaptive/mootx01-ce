//! BlobObserverHub: the channel multiplexer for blob change notifications.

use super::BlobChange;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;

/// Channel multiplexer for blob events. Parallel to `ObserverHub` but
/// for `BlobChange` notifications. Used by SQLite, PostgreSQL and InMemory storage to
/// fan out blob put/delete events to all active subscribers.
#[derive(Default)]
pub(crate) struct BlobObserverHub {
    subscribers: Mutex<Vec<Sender<BlobChange>>>,
}

impl BlobObserverHub {
    /// Create a hub with no subscribers.
    pub fn new() -> Self {
        BlobObserverHub {
            subscribers: Mutex::new(Vec::new()),
        }
    }

    /// Register a new subscriber and return its receiver.
    pub fn subscribe(&self) -> Receiver<BlobChange> {
        let (tx, rx) = channel();
        self.subscribers.lock().unwrap().push(tx);
        rx
    }

    /// Emit a blob change to all active subscribers. Closed channels are
    /// pruned on each emit (same pattern as `ObserverHub::emit`).
    pub fn emit(&self, change: BlobChange) {
        let mut subs = self.subscribers.lock().unwrap();
        subs.retain(|tx| tx.send(change.clone()).is_ok());
    }
}
