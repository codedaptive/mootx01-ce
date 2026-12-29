//! DirtyChainHub: the channel multiplexer for dirty-chain events.

use super::DirtyChainEvent;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;

/// Channel multiplexer for dirty-chain events. Parallel to `BlobObserverHub`
/// but for `DirtyChainEvent` notifications. Used by `HashingRowStore` to fan
/// out hash-on-write dirty-chain events to all active subscribers (Merkle
/// rollup, cache invalidation).
pub struct DirtyChainHub {
    subscribers: Mutex<Vec<Sender<DirtyChainEvent>>>,
}

impl DirtyChainHub {
    pub fn new() -> Self {
        DirtyChainHub {
            subscribers: Mutex::new(Vec::new()),
        }
    }

    /// Register a new subscriber and return its receiver.
    pub fn subscribe(&self) -> Receiver<DirtyChainEvent> {
        let (tx, rx) = channel();
        self.subscribers.lock().unwrap().push(tx);
        rx
    }

    /// Emit a dirty-chain event to all active subscribers. Closed channels
    /// are pruned on each emit (same pattern as `ObserverHub::emit`).
    pub fn emit(&self, event: DirtyChainEvent) {
        let mut subs = self.subscribers.lock().unwrap();
        subs.retain(|tx| tx.send(event.clone()).is_ok());
    }
}
