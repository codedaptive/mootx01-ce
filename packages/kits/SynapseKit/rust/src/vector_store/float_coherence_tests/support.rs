//! Shared setup of the float-coherence tests.

use super::*;

pub(super) const FILED_AT: i64 = 1_700_000_000;

/// SQLite storage with residency `residency` inside its own scratch directory.
/// The caller binds the returned `TempDir` for the whole test.
pub(super) fn open_storage(residency: ResidencyHint) -> (tempfile::TempDir, Arc<dyn Storage>) {
    let scratch = tempfile::Builder::new().prefix("synapsekit-test-").tempdir().expect("create scratch dir");
    let db = scratch.path().join(format!("vk_float_{}.db", Uuid::new_v4()));
    let mut cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: db.to_string_lossy().into_owned(), busy_timeout_secs: 5.0 },
    );
    cfg.residency_hint = residency;
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(cfg).expect("open SQLite"));
    (scratch, storage)
}

/// A SQLite store with no sidecar inside its own scratch directory. The caller
/// binds the returned `TempDir` for the whole test.
pub(super) fn open_store(residency: ResidencyHint) -> (tempfile::TempDir, VectorStore) {
    let (scratch, storage) = open_storage(residency);
    storage.open(&VectorStore::schema_declaration()).expect("open schema");
    (scratch, VectorStore::new(storage, None))
}

pub(super) fn add(store: &VectorStore, item_id: &str, floats: &[f32], model: &str, version: &str) {
    store.add_payload(item_id, 0, &VectorPayload::from_f32(floats), model, version, FILED_AT)
        .expect("add float payload");
}

pub(super) fn ids(hits: &[VectorMatch]) -> Vec<String> {
    hits.iter().map(|h| h.item_id.clone()).collect()
}

/// Four rows at cosine distance exactly 1 from the probe [1, 0]: every
/// candidate is orthogonal to it, so the order among them is the tie-break alone.
pub(super) const TIED_ROWS: [(&str, [f32; 2]); 4] =
    [("t1", [0.0, 1.0]), ("t2", [0.0, -1.0]), ("t3", [0.0, 2.0]), ("t4", [0.0, -3.0])];

/// The engine order of `TIED_ROWS`: content hash, then item id.
pub(super) fn tied_engine_order() -> Vec<&'static str> {
    let mut rows: Vec<(u64, &str)> = TIED_ROWS.iter()
        .map(|(id, v)| (crate::engine::fnv1a64(&VectorPayload::from_f32(v).bytes), *id))
        .collect();
    rows.sort();
    rows.into_iter().map(|(_, id)| id).collect()
}
