//! `Rig`: a SQLite or InMemory estate behind a `TapStorage`, and its store.

use super::*;

// MARK: - Rig

fn inner_storage(backend: Backend) -> (Arc<dyn Storage>, tempfile::TempDir) {
    let scratch = tempfile::Builder::new().prefix("synapsekit-test-").tempdir().expect("create scratch dir");
    let storage: Arc<dyn Storage> = match backend {
        Backend::Sqlite => sqlite_at(&scratch.path().join(format!("smt_{}.db", Uuid::new_v4())).to_string_lossy()),
        Backend::InMemory => Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())),
    };
    (storage, scratch)
}

fn sqlite_at(path: &str) -> Arc<dyn Storage> {
    let cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    );
    Arc::new(SqliteStorage::new(cfg).expect("open SQLite storage"))
}

/// One estate behind a `TapStorage` and its store.
pub(crate) struct Rig {
    backend: Backend,
    pub(crate) tap: Arc<Tap>,
    pub(crate) gate: Arc<HeldObserver>,
    storage: Arc<dyn Storage>,
    pub(crate) store: Arc<VectorStore>,
    _scratch: tempfile::TempDir,
}

impl Rig {
    pub(crate) fn new(backend: Backend) -> Self {
        let (inner, scratch) = inner_storage(backend);
        let gate = Arc::new(HeldObserver::new(inner.observer()));
        let tap = Arc::new(Tap::default());
        let storage: Arc<dyn Storage> = Arc::new(TapStorage { inner, tap: tap.clone(), gate: gate.clone() });
        let store =
            Arc::new(VectorStore::open_with_hnsw_threshold(storage.clone(), HNSW_THRESHOLD).expect("open store"));
        storage.migrate(&VectorRepresentationClaims::schema_declaration()).expect("claims schema");
        storage.migrate(&caller_schema()).expect("caller schema");
        Self { backend, tap, gate, storage, store, _scratch: scratch }
    }

    pub(crate) fn case(&self, what: &str) -> String {
        format!("{:?}: {what}", self.backend)
    }

    fn add(&self, batch: &[VectorPayloadInput]) {
        self.store.add_payloads(batch).expect("ordinary write");
    }

    /// Commits base serving rows for `model` and publishes them.
    pub(crate) fn publish_base(&self, model: &str, prefix: &str, seed: usize, count: usize) {
        self.add(&inputs(model, prefix, seed, count));
        self.store.publish_resident_index().expect("publish base rows");
    }

    /// Stages `batch` through the ordinary route in a caller transaction, which commits.
    pub(crate) fn stage_committed(&self, batch: &[VectorPayloadInput]) {
        self.storage
            .transaction(IsolationLevel::ReadCommitted, &mut |txn: &dyn StorageTransaction| {
                self.store.add_payloads_into(batch, &txn.row_store()).expect("stage in caller transaction");
                Ok(())
            })
            .expect("caller transaction commits");
    }
}
