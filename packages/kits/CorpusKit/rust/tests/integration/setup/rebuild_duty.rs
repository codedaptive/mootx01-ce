use corpus_kit::{Algorithm, BM25Parameters, BM25ResidentIndex, InvertedIndexStore, TermFreqTable};
use persistence_kit::{ResidentIndexBudget, ResidentMemoryLedger};
use queuekit::{PersistenceKitBackend, QueueClaimGate, QueueKit, StreamId};
use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

#[derive(Default)]
struct GateState {
    open: bool,
    asks: usize,
    armed: bool,
    held: bool,
}

#[derive(Default)]
pub(crate) struct Gate {
    state: Mutex<GateState>,
    changed: Condvar,
}

impl QueueClaimGate for Gate {
    fn may_claim(&self) -> bool {
        let mut state = self.state.lock().unwrap();
        state.asks += 1;
        state.open
    }
}

impl Gate {
    pub(crate) fn open(&self) {
        self.state.lock().unwrap().open = true;
    }

    pub(crate) fn asks(&self) -> usize {
        self.state.lock().unwrap().asks
    }

    pub(crate) fn close(&self) {
        self.state.lock().unwrap().open = false;
    }

    pub(crate) fn open_and_hold_build(&self) {
        let mut state = self.state.lock().unwrap();
        state.armed = true;
        state.open = true;
    }

    fn hold_build(&self) {
        let mut state = self.state.lock().unwrap();
        if !state.armed { return; }
        state.armed = false;
        state.held = true;
        self.changed.notify_all();
        drop(self.changed.wait_while(state, |s| s.held).unwrap());
    }

    pub(crate) fn wait_held(&self) {
        let (state, _) = self.changed.wait_timeout_while(
            self.state.lock().unwrap(), Duration::from_secs(30), |s| !s.held,
        ).unwrap();
        assert!(state.held, "duty did not reach the aside build hold");
    }

    pub(crate) fn release(&self, continue_build: bool) {
        let mut state = self.state.lock().unwrap();
        state.open = continue_build;
        state.held = false;
        self.changed.notify_all();
    }
}

pub(crate) fn fixture() -> (Arc<InvertedIndexStore>, &'static ResidentMemoryLedger,
    Arc<QueueKit<PersistenceKitBackend>>, Arc<Gate>, BM25ResidentIndex, Arc<dyn persistence_kit::Storage>) {
    let storage = super::storage();
    let ledger = Box::leak(Box::new(ResidentMemoryLedger::new(ResidentIndexBudget::Bytes(10_000_000), Some(10_000_000))));
    let store = InvertedIndexStore::open_with_resident_memory_ledger(&storage, ledger).unwrap();
    store.index("anchor", &["common".into(), "red".into()]).unwrap();
    store.top_k(&["red".into()], 10, BM25Parameters::default(), Algorithm::Wand).unwrap();
    let queue_storage = super::storage();
    PersistenceKitBackend::open_schema(queue_storage.as_ref()).unwrap();
    let queue = Arc::new(QueueKit::new(PersistenceKitBackend::new(queue_storage)));
    let gate = Arc::new(Gate::default());
    let build_gate = Arc::clone(&gate);
    store.seam_set_aside_build_hold(Some(Arc::new(move || build_gate.hold_build())));
    (store, ledger, queue, gate, fresh(false), storage)
}

pub(crate) fn fresh(include_during: bool) -> BM25ResidentIndex {
    let mut lengths = HashMap::from([("anchor".to_string(), 2)]);
    let mut common = HashMap::from([("anchor".to_string(), 1)]);
    let mut red = HashMap::from([("anchor".to_string(), 1)]);
    for n in 0..1025 {
        let id = format!("d{n:04}");
        lengths.insert(id.clone(), if n == 0 { 2 } else { 1 });
        common.insert(id.clone(), 1);
        if n == 0 { red.insert(id, 1); }
    }
    if include_during {
        lengths.insert("during".into(), 2);
        common.insert("during".into(), 1);
        red.insert("during".into(), 1);
    }
    let frequencies = TermFreqTable::from([("common".into(), common), ("red".into(), red)]);
    BM25ResidentIndex::new(&frequencies, &lengths)
}

pub(crate) fn cross_bound(store: &InvertedIndexStore) {
    let items: Vec<_> = (0..1025).map(|n| {
        let tokens = if n == 0 { vec!["common".into(), "red".into()] } else { vec!["common".into()] };
        (format!("d{n:04}"), tokens)
    }).collect();
    let refs: Vec<_> = items.iter().map(|(id, tokens)| (id.as_str(), tokens.as_slice())).collect();
    assert!(store.index_batch(&refs).unwrap().is_empty());
}

pub(crate) fn drop_by_mismatched_prior(store: &InvertedIndexStore, storage: &Arc<dyn persistence_kit::Storage>, id: &str) {
    store.begin_writes();
    let mut change = None;
    storage.transaction(persistence_kit::IsolationLevel::Serializable, &mut |txn| {
        change = Some(store.index_into(id, &["red".into(), "common".into()], txn.row_store().as_ref())?);
        Ok(())
    }).unwrap();
    let mut change = change.unwrap();
    change.prior_terms = None;
    store.commit_writes(&[change]);
}

pub(crate) fn stream() -> StreamId { StreamId("bm25-rebuild".into()) }

pub(crate) fn wait_for(mut predicate: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(30);
    while !predicate() {
        assert!(Instant::now() < deadline, "rebuild duty did not reach the expected state");
        std::thread::yield_now();
    }
}
