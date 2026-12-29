//! `HeldObserver`: a forwarding `vectors` change stream a test can hold, release and replay.

use super::*;

// MARK: - Held observer

/// A forwarding `StorageObserver` over the backend's `vectors` change stream. Pumping occurs
/// on plain row calls, transaction ends, and gate operations. While held, pumped changes
/// queue; `release` delivers them in order; `redeliver` sends a change again.
pub(super) struct HeldObserver {
    pub(super) inner: Arc<dyn StorageObserver>,
    pub(super) tap: Mutex<Receiver<TableChange>>,
    pub(super) state: Mutex<HeldState>,
}

#[derive(Default)]
pub(super) struct HeldState {
    pub(super) holding: bool,
    pub(super) held: Vec<TableChange>,
    pub(super) accepted: Vec<TableChange>,
    subscribers: Vec<(BTreeSet<StorageEvent>, Sender<TableChange>)>,
}

impl HeldState {
    fn fan_out(&mut self, change: TableChange) {
        self.subscribers
            .retain(|(events, tx)| !events.contains(&change.event) || tx.send(change.clone()).is_ok());
    }
}

impl HeldObserver {
    pub(super) fn new(inner: Arc<dyn StorageObserver>) -> Self {
        let events = BTreeSet::from([StorageEvent::Insert, StorageEvent::Update, StorageEvent::Delete]);
        let tap = inner.observe("vectors", events).expect("observe vectors");
        Self { inner, tap: Mutex::new(tap), state: Mutex::new(HeldState::default()) }
    }

    pub(super) fn pump(&self) {
        let tap = self.tap.lock().expect("tap lock");
        let mut state = self.state.lock().expect("gate lock");
        while let Ok(change) = tap.try_recv() {
            state.accepted.push(change.clone());
            if state.holding {
                state.held.push(change);
            } else {
                state.fan_out(change);
            }
        }
    }

    pub(super) fn hold(&self) {
        self.pump();
        self.state.lock().expect("gate lock").holding = true;
    }

    pub(super) fn release(&self) {
        self.pump();
        let mut state = self.state.lock().expect("gate lock");
        state.holding = false;
        for change in std::mem::take(&mut state.held) {
            state.fan_out(change);
        }
    }

    pub(super) fn redeliver(&self, change: TableChange) {
        self.state.lock().expect("gate lock").fan_out(change);
    }

    pub(super) fn accepted(&self) -> Vec<TableChange> {
        self.pump();
        self.state.lock().expect("gate lock").accepted.clone()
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
