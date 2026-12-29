//! Store openers the lifecycle tests share: a temp SQLite estate, opened plain or disk-backed.

use super::*;

// ── Helpers ────────────────────────────────────────────────────────────────

/// A fresh SQLite path inside its own scratch directory. The caller binds
/// the returned `TempDir` for the whole test: dropping it, on return or on
/// panic, removes the database together with its `-wal` / `-shm` files and
/// the `.vectors.vec` sidecar the store derives from the path.
pub(super) fn tmp_db() -> (tempfile::TempDir, String) {
    let scratch = tempfile::Builder::new()
        .prefix("synapsekit-test-")
        .tempdir()
        .expect("create scratch dir");
    let path = scratch
        .path()
        .join(format!("vk_lc_{}.db", Uuid::new_v4()))
        .to_string_lossy()
        .to_string();
    (scratch, path)
}

pub(super) fn open_store(path: &str) -> VectorStore {
    let cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(cfg).expect("open SQLite"));
    // Low HNSW threshold so tests don't build a graph (binary lane only).
    VectorStore::open_with_hnsw_threshold(storage, 100_000).expect("open VectorStore")
}

/// Open a VectorStore AND retain a direct handle to the underlying storage.
/// Used by the generation-bound test, which needs raw row-level queries to
/// count distinct generations and total row counts independently of the
/// VectorStore's serving-generation filter.
pub(super) fn open_store_with_storage(path: &str) -> (VectorStore, Arc<dyn Storage>) {
    let cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(cfg).expect("open SQLite"));
    let store = VectorStore::open_with_hnsw_threshold(Arc::clone(&storage), 100_000)
        .expect("open VectorStore");
    (store, storage)
}

/// Open a VectorStore with `ResidencyHint::DiskBacked`. Float queries on this
/// store take the table-scan path (`float_scan_from_table`), not the resident
/// float index, so the scan's generation reporting is exercised directly.
pub(super) fn open_store_disk_backed(path: &str) -> VectorStore {
    let mut cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string(),
            busy_timeout_secs: 5.0,
        },
    );
    cfg.residency_hint = ResidencyHint::DiskBacked;
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(cfg).expect("open SQLite"));
    VectorStore::open_with_hnsw_threshold(storage, 100_000).expect("open VectorStore")
}
