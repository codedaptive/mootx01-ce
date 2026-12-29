//! The shadow mutation rig's held observer: a forwarding `StorageObserver`
//! over the backend's `vectors` change stream that a test can hold and
//! release. The rig is tests/integration/support/shadow_mutation_rig.rs.

use std::collections::BTreeSet;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

use persistence_kit::error::StorageResult;
use persistence_kit::observer::{
    BlobChange, DirtyChainEvent, StorageEvent, StorageObserver, TableChange,
};

/// A forwarding `StorageObserver` over the backend's `vectors` change stream. Pumping occurs
/// on plain row calls, transaction ends, and gate operations. While held, pumped changes
/// queue; `release` delivers them in order.
pub(crate) struct HeldObserver {
    inner: Arc<dyn StorageObserver>,
    tap: Mutex<Receiver<TableChange>>,
    state: Mutex<HeldState>,
}

#[derive(Default)]
struct HeldState {
    holding: bool,
    held: Vec<TableChange>,
    subscribers: Vec<(BTreeSet<StorageEvent>, Sender<TableChange>)>,
}

impl HeldState {
    fn fan_out(&mut self, change: TableChange) {
        self.subscribers
            .retain(|(events, tx)| !events.contains(&change.event) || tx.send(change.clone()).is_ok());
    }
}

impl HeldObserver {
    pub(crate) fn new(inner: Arc<dyn StorageObserver>) -> Self {
        let events = BTreeSet::from([StorageEvent::Insert, StorageEvent::Update, StorageEvent::Delete]);
        let tap = inner.observe("vectors", events).expect("observe vectors");
        Self { inner, tap: Mutex::new(tap), state: Mutex::new(HeldState::default()) }
    }

    pub(crate) fn pump(&self) {
        let tap = self.tap.lock().expect("tap lock");
        let mut state = self.state.lock().expect("gate lock");
        while let Ok(change) = tap.try_recv() {
            if state.holding {
                state.held.push(change);
            } else {
                state.fan_out(change);
            }
        }
    }

    pub(crate) fn hold(&self) {
        self.pump();
        self.state.lock().expect("gate lock").holding = true;
    }

    pub(crate) fn release(&self) {
        self.pump();
        let mut state = self.state.lock().expect("gate lock");
        state.holding = false;
        for change in std::mem::take(&mut state.held) {
            state.fan_out(change);
        }
    }
}

impl StorageObserver for HeldObserver {
    fn observe(&self, table: &str, events: BTreeSet<StorageEvent>) -> StorageResult<Receiver<TableChange>> {
        if table != "vectors" {
            return self.inner.observe(table, events);
        }
        let (tx, rx) = channel();
        self.state.lock().expect("gate lock").subscribers.push((events, tx));
        Ok(rx)
    }

    fn observe_blobs(&self) -> Receiver<BlobChange> {
        self.inner.observe_blobs()
    }

    fn observe_dirty_chain(&self) -> Receiver<DirtyChainEvent> {
        self.inner.observe_dirty_chain()
    }
}
