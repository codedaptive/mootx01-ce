//! `Rig`: one estate behind a `TapStorage`, its store and its claims ledger; the backends it opens.

use super::*;

// MARK: - Rig

/// The registry row of one model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Reg {
    pub(super) serving: i64,
    pub(super) shadow: Option<i64>,
    pub(super) state: Option<String>,
}

/// What a store reports about its models, for before/after comparisons.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Memory {
    pub(super) serving: Vec<i64>,
    pub(super) peaks: Vec<i64>,
    pub(super) building: BTreeMap<String, i64>,
}

fn inner_storage(backend: Backend) -> (Arc<dyn Storage>, tempfile::TempDir) {
    let scratch = tempfile::Builder::new().prefix("synapsekit-test-").tempdir().expect("create scratch dir");
    let storage: Arc<dyn Storage> = match backend {
        Backend::Sqlite => sqlite_at(&scratch.path().join(format!("smt_{}.db", Uuid::new_v4())).to_string_lossy()),
        Backend::InMemory => Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())),
    };
    (storage, scratch)
}

pub(super) fn sqlite_at(path: &str) -> Arc<dyn Storage> {
    let cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    );
    Arc::new(SqliteStorage::new(cfg).expect("open SQLite storage"))
}

/// One estate behind a `TapStorage`, its store and its claims ledger.
pub(super) struct Rig {
    pub(super) backend: Backend,
    pub(super) inner: Arc<dyn Storage>,
    pub(super) tap: Arc<Tap>,
    pub(super) gate: Arc<HeldObserver>,
    pub(super) storage: Arc<dyn Storage>,
    pub(super) store: Arc<VectorStore>,
    pub(super) claims: VectorRepresentationClaims,
    _scratch: tempfile::TempDir,
}

impl Rig {
    pub(super) fn new(backend: Backend) -> Self {
        let (inner, scratch) = inner_storage(backend);
        Self::over(backend, inner, scratch)
    }

    pub(super) fn over(backend: Backend, inner: Arc<dyn Storage>, scratch: tempfile::TempDir) -> Self {
        let gate = Arc::new(HeldObserver::new(inner.observer()));
        let tap = Arc::new(Tap::default());
        let storage: Arc<dyn Storage> =
            Arc::new(TapStorage { inner: inner.clone(), tap: tap.clone(), gate: gate.clone() });
        let store =
            Arc::new(VectorStore::open_with_hnsw_threshold(storage.clone(), HNSW_THRESHOLD).expect("open store"));
        storage.migrate(&VectorRepresentationClaims::schema_declaration()).expect("claims schema");
        storage.migrate(&caller_schema()).expect("caller schema");
        let claims = VectorRepresentationClaims::new(storage.clone());
        Self { backend, inner, tap, gate, storage, store, claims, _scratch: scratch }
    }

    pub(super) fn case(&self, what: &str) -> String {
        format!("{:?}: {what}", self.backend)
    }
}
