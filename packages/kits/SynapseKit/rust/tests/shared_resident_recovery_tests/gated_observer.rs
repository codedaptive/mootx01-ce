//! `GatedObserver`: a forwarding `vectors` change stream that holds, releases and
//! redelivers notifications on a script.

use super::*;

// MARK: - Storage decorator

/// A forwarding `StorageObserver` over PersistenceKit's `vectors` change stream.
///
/// One tap on the backend records every `vectors` change in emission order. Subscribers
/// (the store) get the changes through `observe`. While held, changes queue, and `release`
/// delivers them in order. `redeliver` sends a change again, for duplicate replay. Changes
/// move to subscribers at `pump` points: each decorator transaction end, and each script call.
pub(super) struct GatedObserver {
    pub(super) inner: Arc<dyn StorageObserver>,
    tap: Mutex<Receiver<TableChange>>,
    pub(super) state: Mutex<GateState>,
}

#[derive(Default)]
pub(super) struct GateState {
    holding: bool,
    pub(super) held: Vec<TableChange>,
    pub(super) accepted: Vec<TableChange>,
    subscribers: Vec<(BTreeSet<StorageEvent>, Sender<TableChange>)>,
    pub(super) subscriptions: usize,
    pub(super) duplicates: usize,
}

impl GateState {
    fn accept(&mut self, change: TableChange) {
        self.accepted.push(change.clone());
        if self.holding {
            self.held.push(change);
        } else {
            self.fan_out(change);
        }
    }

    /// Sends `change` to each subscriber that asked for its event, and drops closed ones.
    fn fan_out(&mut self, change: TableChange) {
        self.subscribers.retain(|(events, tx)| {
            !events.contains(&change.event) || tx.send(change.clone()).is_ok()
        });
    }
}

impl GatedObserver {
    pub(super) fn new(inner: Arc<dyn StorageObserver>) -> Self {
        let events = BTreeSet::from([StorageEvent::Insert, StorageEvent::Update, StorageEvent::Delete]);
        let tap = inner.observe(VECTORS, events).expect("observe vectors");
        Self {
            inner,
            tap: Mutex::new(tap),
            state: Mutex::new(GateState::default()),
        }
    }

    /// Moves every change the backend has emitted so far through the gate.
    pub(super) fn pump(&self) {
        let tap = self.tap.lock().expect("tap lock");
        let mut state = self.state.lock().expect("gate lock");
        while let Ok(change) = tap.try_recv() {
            state.accept(change);
        }
    }

    /// Queues subscriber deliveries from now until `release`.
    pub(super) fn hold(&self) {
        self.pump();
        self.state.lock().expect("gate lock").holding = true;
    }

    /// Ends the hold and delivers what it queued, in order.
    pub(super) fn release(&self) {
        self.pump();
        let mut state = self.state.lock().expect("gate lock");
        state.holding = false;
        for change in std::mem::take(&mut state.held) {
            state.fan_out(change);
        }
    }

    /// Delivers a copy of an earlier change to subscribers again.
    pub(super) fn redeliver(&self, change: TableChange) {
        let mut state = self.state.lock().expect("gate lock");
        state.duplicates += 1;
        state.fan_out(change);
    }

    /// Every `vectors` change the backend has emitted, in order.
    pub(super) fn accepted(&self) -> Vec<TableChange> {
        self.pump();
        self.state.lock().expect("gate lock").accepted.clone()
    }

    /// The item ids of the changes queued by the current hold.
    pub(super) fn held_items(&self) -> Vec<String> {
        let state = self.state.lock().expect("gate lock");
        state.held.iter().filter_map(item_of).map(str::to_string).collect()
    }

    pub(super) fn subscriptions(&self) -> usize {
        self.state.lock().expect("gate lock").subscriptions
    }

    pub(super) fn duplicates(&self) -> usize {
        self.state.lock().expect("gate lock").duplicates
    }
}

impl StorageObserver for GatedObserver {
    fn observe(
        &self,
        table: &str,
        events: BTreeSet<StorageEvent>,
    ) -> StorageResult<Receiver<TableChange>> {
        if table != VECTORS {
            return self.inner.observe(table, events);
        }
        let (tx, rx) = channel();
        let mut state = self.state.lock().expect("gate lock");
        state.subscriptions += 1;
        state.subscribers.push((events, tx));
        Ok(rx)
    }

    fn observe_blobs(&self) -> Receiver<BlobChange> {
        self.inner.observe_blobs()
    }

    fn observe_dirty_chain(&self) -> Receiver<DirtyChainEvent> {
        self.inner.observe_dirty_chain()
    }
}
