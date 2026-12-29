//! The scratch folder and the SQLite store with a budget and an HNSW threshold that
//! the projection tests use.

use super::*;

/// Open a VectorStore with a custom HNSW activation threshold on a SQLite
/// database in `dir`, charging a private ledger whose cap is `budget`. Used by
/// projection-literal tests that must control which branch of the projection
/// fires for 10_000 records.
///
/// SQLite, not InMemory: these tests write 10_000 rows one by one, and the
/// InMemory backend's upsert scans every stored row for a conflict, so 10_000
/// writes cost ~50 million row comparisons (~15 s). SQLite finds the conflict
/// through its unique index. The gate reads the same row count and stride
/// through the row store on either backend, so the projection and the
/// assertions are unchanged.
pub(super) fn store_with_budget_and_hnsw_threshold(
    dir: &Path,
    budget: ResidentIndexBudget,
    hnsw_threshold: u32,
) -> VectorStore {
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: dir.join("admission.sqlite").to_string_lossy().to_string(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).expect("open SQLite"));
    VectorStore::open_with_hnsw_threshold(storage, hnsw_threshold)
        .expect("VectorStore::open_with_hnsw_threshold must succeed on SQLite")
        .with_resident_memory_ledger(private_ledger(budget))
}

/// A scratch directory for one test's SQLite database. Bind it for the whole
/// test: dropping it removes the database and its `-wal` / `-shm` files.
pub(super) fn scratch_dir() -> tempfile::TempDir {
    tempfile::Builder::new()
        .prefix("synapsekit-admission-")
        .tempdir()
        .expect("create scratch dir")
}
