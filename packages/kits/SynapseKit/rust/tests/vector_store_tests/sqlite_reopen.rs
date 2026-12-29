// codechi:test rit
//! SQLite: a fresh-schema round trip, find_nearest after a reopen.

use super::*;

// ---------------------------------------------------------------------------
// SQLite round-trip test (real on-disk backend)
// ---------------------------------------------------------------------------
// This test validates that the schema serialises and deserialises correctly
// through a real SQLite file. The in-memory backend does not exercise reopen decoding.

#[test]
fn sqlite_round_trip_fresh_schema() {
    use std::path::PathBuf;
    use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage};

    // Dropped at the end of the test, on return or on panic, removing every
    // file the test wrote inside it (database, -wal / -shm, sidecar).
    let scratch = tempfile::Builder::new().prefix("synapsekit-test-").tempdir().expect("create scratch dir");
    let dir = scratch.path();
    let db_path: PathBuf = dir.join(format!("vk_lane_f_test_{}.db", Uuid::new_v4()));
    let path_str = db_path.to_string_lossy().to_string();

    let make_storage = || -> Arc<dyn Storage> {
        let cfg = EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite {
                path: path_str.clone(),
                busy_timeout_secs: 5.0,
            },
        );
        Arc::new(SqliteStorage::new(cfg).expect("open SQLite"))
    };

    // --- write phase ---
    {
        let store = VectorStore::open(make_storage()).expect("open store for write");
        let e1 = Engram::new(0xCAFE_BABE_DEAD_BEEF, 0x1, 0x2, 0x3);
        let e2 = Engram::new(0x0, 0xFFFF_FFFF, 0x0, 0xAAAA_BBBB);
        store.add_vector("item-sql-1", &e1, "test-model", "1.0", FILED_AT_1).unwrap();
        store.add_vector("item-sql-2", &e2, "test-model", "1.0", FILED_AT_2).unwrap();
    }

    // --- read phase (reopen) ---
    {
        // Calling open() again on an existing schema is idempotent (CREATE IF NOT EXISTS).
        let store = VectorStore::open(make_storage()).expect("open store for read");

        let e1 = Engram::new(0xCAFE_BABE_DEAD_BEEF, 0x1, 0x2, 0x3);
        let e2 = Engram::new(0x0, 0xFFFF_FFFF, 0x0, 0xAAAA_BBBB);

        assert_eq!(store.get_vector("item-sql-1", "test-model").unwrap(), Some(e1));
        assert_eq!(store.get_vector("item-sql-2", "test-model").unwrap(), Some(e2));
        assert_eq!(store.get_vector("item-sql-1", "other-model").unwrap(), None);

        // vectors_for_item — row present with correct fields
        let all_1 = store.vectors_for_item("item-sql-1").unwrap();
        assert_eq!(all_1.len(), 1);
        assert_eq!(all_1[0].item_id, "item-sql-1");
        assert_eq!(all_1[0].vector_index, 0);
    }
}

// ---------------------------------------------------------------------------
// Cross-restart conformance: find_nearest survives a drop-and-reopen over the
// SAME on-disk SQLite file.
// ---------------------------------------------------------------------------
// The deliverable the SQLite backend exists for: after the writing store is
// dropped (nothing stays resident), a NEW VectorStore on the same file must
// rebuild the resident binary array from the durable `vectors` table on first
// search, so find_nearest returns the persisted vector at distance 0. The SQLite
// backend hands `id` back as Text and `filed_at` as Int, which the row
// decoders must tolerate (decode_stored_vector_light), or find_nearest sees
// an empty array on reopen.

#[test]
fn find_nearest_survives_reopen_sqlite() {
    use std::path::PathBuf;
    use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage};

    // Dropped at the end of the test, on return or on panic, removing every
    // file the test wrote inside it (database, -wal / -shm, sidecar).
    let scratch = tempfile::Builder::new().prefix("synapsekit-test-").tempdir().expect("create scratch dir");
    let dir = scratch.path();
    let db_path: PathBuf = dir.join(format!("vk_reopen_find_{}.db", Uuid::new_v4()));
    let path_str = db_path.to_string_lossy().to_string();

    let make_storage = || -> Arc<dyn Storage> {
        let cfg = EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite {
                path: path_str.clone(),
                busy_timeout_secs: 5.0,
            },
        );
        Arc::new(SqliteStorage::new(cfg).expect("open SQLite"))
    };

    let engram = Engram::new(
        0xDEAD_BEEF_CAFE_BABE,
        0x0123_4567_89AB_CDEF,
        0xFFFF_0000_FFFF_0000,
        0x0000_FFFF_0000_FFFF,
    );

    // Session 1: write a vector over a real SQLite estate, then drop the store
    // so nothing stays resident.
    {
        let store = VectorStore::open(make_storage()).expect("open store for write");
        store
            .add_vector("drawer-reopen", &engram, "minilm", "1.0.0", FILED_AT_1)
            .expect("add");
    }

    // Session 2: a brand-new VectorStore over the SAME on-disk estate. The
    // persisted vector must decode from the SQLite read-back primitives, or
    // find_nearest returns nothing.
    {
        let store = VectorStore::open(make_storage()).expect("open store for read");
        let matches = store.find_nearest(&engram, "minilm", 5).expect("find_nearest");
        // The reopened store rebuilt the resident array from the table and
        // ranks the identical probe at Hamming distance 0.
        assert!(
            matches
                .iter()
                .any(|m| m.item_id == "drawer-reopen" && m.distance == 0),
            "find_nearest over a reopened SQLite estate must surface the persisted vector at distance 0; got {matches:?}"
        );
    }
}
