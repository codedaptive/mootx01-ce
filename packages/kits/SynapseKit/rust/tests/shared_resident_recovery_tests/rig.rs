//! `Rig`: one InMemory estate behind a `ForeignCommitStorage`, and its shared store.

use super::*;

// MARK: - Rig

/// One estate behind the forwarding storage, and its shared store. Every fixture gets the
/// store from `shared_for` on the same storage object, so a second call returns this handle.
pub(super) struct Rig {
    pub(super) foreign: Arc<ForeignCommitStorage>,
    pub(super) storage: Arc<dyn Storage>,
    pub(super) store: Arc<VectorStore>,
    pub(super) sidecar: Option<PathBuf>,
    _scratch: tempfile::TempDir,
}

impl Rig {
    /// A fresh estate with its schema open. The store has a sidecar when `with_sidecar`.
    pub(super) fn new(with_sidecar: bool) -> Self {
        let scratch = scratch_dir();
        let foreign = Arc::new(ForeignCommitStorage::new(inner_storage()));
        let storage: Arc<dyn Storage> = foreign.clone();
        open_schema(&storage);
        let sidecar = with_sidecar.then(|| scratch.path().join("resident.vec"));
        let store = VectorStore::shared_for(storage.clone(), sidecar.clone()).expect("shared store");
        Self {
            foreign,
            storage,
            store,
            sidecar,
            _scratch: scratch,
        }
    }

    /// Publishes the committed base rows through a deferred window.
    pub(super) fn publish_base(&self) -> Expected {
        let base = committed_items();
        self.store.begin_deferred_index().expect("begin base window");
        self.store.add_payloads(&inputs(MODEL, &base)).expect("commit base rows");
        self.store.publish_resident_index().expect("publish base rows");
        base.into_iter().collect()
    }

    /// Commits `count` rows into a deferred window. With a sidecar, a failed publish
    /// leaves recovery owed; without one, caller staging rolls back while the committed
    /// window remains pending. Returns `expected` with the committed window applied.
    pub(super) fn owe_publication(&self, count: usize, expected: &Expected) -> Expected {
        let window = window_items(count);
        self.store.begin_deferred_index().expect("begin window");
        self.store.add_payloads(&inputs(MODEL, &window)).expect("stage window");
        match &self.sidecar {
            Some(sidecar) => fail_sidecar_publish(&self.store, sidecar),
            None => stage_in_transaction(&self.storage, &self.store, &inputs(MODEL, &aborted_items()), false),
        }
        let mut served = expected.clone();
        served.extend(window);
        served
    }

    /// Every durable `vectors` and `vector_generations` row, in full, in key order.
    pub(super) fn durable_state(&self) -> (Vec<Row>, Vec<Row>) {
        (
            rows_in(&self.storage, VECTORS, VECTOR_ORDER),
            rows_in(&self.storage, "vector_generations", &["model_id"]),
        )
    }
}
