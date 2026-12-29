//! `Rig`: one InMemory estate behind a `TapStorage`, and its store.

use super::*;

// MARK: - Rig

fn inner_storage(backend: Backend) -> Arc<dyn Storage> {
    match backend {
        Backend::InMemory => Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())),
    }
}

/// One estate behind a `TapStorage` and its store.
pub(super) struct Rig {
    pub(super) tap: Arc<Tap>,
    pub(super) gate: Arc<HeldObserver>,
    pub(super) storage: Arc<dyn Storage>,
    pub(super) store: Arc<VectorStore>,
}

impl Rig {
    pub(super) fn new(backend: Backend) -> Self {
        let inner = inner_storage(backend);
        let gate = Arc::new(HeldObserver::new(inner.observer()));
        let tap = Arc::new(Tap::default());
        let storage: Arc<dyn Storage> = Arc::new(TapStorage { inner, tap: tap.clone(), gate: gate.clone() });
        let store =
            Arc::new(VectorStore::open_with_hnsw_threshold(storage.clone(), HNSW_THRESHOLD).expect("open store"));
        storage.migrate(&VectorRepresentationClaims::schema_declaration()).expect("claims schema");
        storage.migrate(&caller_schema()).expect("caller schema");
        Self { tap, gate, storage, store }
    }

    fn add(&self, batch: &[VectorPayloadInput]) {
        self.store.add_payloads(batch).expect("ordinary write");
    }

    /// Commits base serving rows for `model` and publishes them.
    pub(super) fn publish_base(&self, model: &str, prefix: &str, seed: usize, count: usize) {
        self.add(&inputs(model, prefix, seed, count));
        self.store.publish_resident_index().expect("publish base rows");
    }

    /// Stages `batch` through the ordinary route in a caller transaction, which commits.
    pub(super) fn stage_committed(&self, batch: &[VectorPayloadInput]) {
        self.storage
            .transaction(IsolationLevel::ReadCommitted, &mut |txn: &dyn StorageTransaction| {
                self.store.add_payloads_into(batch, &txn.row_store()).expect("stage in caller transaction");
                Ok(())
            })
            .expect("caller transaction commits");
    }

    /// The best binary hit for engram `seed`: (item, distance, generation).
    pub(super) fn top(&self, model: &str, seed: usize) -> Option<(String, i32, i64)> {
        self.store
            .find_nearest(&engram(seed), model, 1)
            .expect("find_nearest")
            .into_iter()
            .next()
            .map(|hit| (hit.item_id, hit.distance, hit.generation))
    }
}
