// codechi:test rit
//! find_nearest after a reopen with a sidecar; the default sidecar path.

use super::*;

// ---------------------------------------------------------------------------
// Cross-restart conformance WITH a .vec sidecar. The resident array is
// persisted to the sidecar via flush() and reloaded on reopen. No table rebuild
// is required when the sidecar parses successfully and live_count (recomputed
// from the tombstone bitmap) matches the table row count (sidecar_rebuild_count
// stays 0). Either way, the reopened find_nearest top-k is identical.
// ---------------------------------------------------------------------------

#[test]
fn find_nearest_survives_reopen_sqlite_with_sidecar() {
    use std::path::PathBuf;
    use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage};

    // Dropped at the end of the test, on return or on panic, removing every
    // file the test wrote inside it (database, -wal / -shm, sidecar).
    let scratch = tempfile::Builder::new().prefix("synapsekit-test-").tempdir().expect("create scratch dir");
    let dir = scratch.path();
    let stamp = Uuid::new_v4();
    let db_path: PathBuf = dir.join(format!("vk_reopen_sidecar_{stamp}.db"));
    let sidecar_path: PathBuf = dir.join(format!("vk_reopen_sidecar_{stamp}.vec"));
    let path_str = db_path.to_string_lossy().to_string();

    let make_storage = || -> Arc<dyn Storage> {
        let cfg = EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite {
                path: path_str.clone(),
                busy_timeout_secs: 5.0,
            },
        );
        let storage = SqliteStorage::new(cfg).expect("open SQLite");
        // `new()` (sidecar path) does not open the schema; do it explicitly so
        // the `vectors` table exists before the store writes.
        storage
            .open(&VectorStore::schema_declaration())
            .expect("open schema");
        Arc::new(storage)
    };

    let e_a = Engram::new(0xAAAA_AAAA_AAAA_AAAA, 0x1, 0x2, 0x3);
    let e_b = Engram::new(0x0, 0xFFFF_FFFF_FFFF_FFFF, 0x0, 0xBBBB_CCCC_DDDD_EEEE);

    // Pre-close ranking captured from the writing session, to assert the
    // reopened session is identical.
    let pre_close: Vec<(String, i32)>;

    // Session 1: write two vectors WITH a sidecar, flush so the sidecar is
    // persisted, then drop the store.
    {
        let store = VectorStore::new(make_storage(), Some(sidecar_path.clone()));
        store
            .add_vector("alpha", &e_a, "minilm", "1.0.0", FILED_AT_1)
            .expect("add alpha");
        store
            .add_vector("beta", &e_b, "minilm", "1.0.0", FILED_AT_2)
            .expect("add beta");
        store.flush().expect("flush sidecar");
        let matches = store.find_nearest(&e_a, "minilm", 5).expect("find_nearest");
        pre_close = matches
            .iter()
            .map(|m| (m.item_id.clone(), m.distance))
            .collect();
    }

    // Session 2: a new store on the SAME db AND the SAME sidecar. Because the
    // sidecar live_count matches the table row count, the array loads from the
    // sidecar with no rebuild (sidecar_rebuild_count stays 0).
    {
        let store = VectorStore::new(make_storage(), Some(sidecar_path.clone()));
        let matches = store.find_nearest(&e_a, "minilm", 5).expect("find_nearest reopen");
        let post: Vec<(String, i32)> = matches
            .iter()
            .map(|m| (m.item_id.clone(), m.distance))
            .collect();
        assert_eq!(post, pre_close, "reopened top-k must equal pre-close top-k");
        assert!(post.iter().any(|(id, d)| id == "alpha" && *d == 0));
        assert_eq!(
            store.sidecar_rebuild_count(),
            0,
            "a current sidecar must load without a table rebuild"
        );
    }
}

// default_sidecar_path derives a `.vec` path beside the SQLite database, and
// returns None for non-file (in-memory) backends.
#[test]
fn default_sidecar_path_derives_vec_beside_sqlite_and_none_for_inmemory() {
    use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage};
    use std::path::PathBuf;

    // SQLite backend → `<estate>.vectors.vec` beside the database file.
    // Dropped at the end of the test, on return or on panic, removing every
    // file the test wrote inside it (database, -wal / -shm, sidecar).
    let scratch = tempfile::Builder::new().prefix("synapsekit-test-").tempdir().expect("create scratch dir");
    let db_path = scratch.path().join(format!("vk_sidecar_path_{}.sqlite", Uuid::new_v4()));
    let cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: db_path.to_string_lossy().to_string(),
            busy_timeout_secs: 5.0,
        },
    );
    let sqlite: Arc<dyn Storage> = Arc::new(SqliteStorage::new(cfg).expect("open SQLite"));
    let derived = VectorStore::default_sidecar_path(&sqlite).expect("sqlite backend yields a sidecar path");
    let expected: PathBuf = db_path.with_extension("vectors.vec");
    assert_eq!(derived, expected);
    assert_eq!(derived.extension().and_then(|e| e.to_str()), Some("vec"));

    // In-memory backend → no local sidecar (rebuilds from table each open).
    let mem: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    assert!(VectorStore::default_sidecar_path(&mem).is_none());
}
