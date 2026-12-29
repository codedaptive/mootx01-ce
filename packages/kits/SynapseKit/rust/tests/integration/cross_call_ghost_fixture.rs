// codechi:test zit
//! The cross-call ghost fixture: its capture and the rebuild on reopen.

use crate::bulk_ingest_fixtures::*;
use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, upgrade_storage_layout};
use std::path::Path;
use synapsekit::{ResidentArrayStore, VectorStore};
use engram_lib::Engram;

// ── Pre-fix fixture: a sidecar that 5.0.1 wrote for a cross-call revision ─────

#[test]
#[ignore = "one-time capture of the immutable 5.0.1 fixture; run only with --ignored"]
fn capture_rust_cross_call_ghost_fixture() {
    let fixture_dir = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../Tests/Fixtures/bulk_ingest"));
    let vec_dst = fixture_dir.join("rust_cross_call_ghost_5.0.1.vec");
    let db_dst = fixture_dir.join("rust_cross_call_ghost_5.0.1.sqlite3");
    assert!(
        !vec_dst.exists() && !db_dst.exists(),
        "the 5.0.1 fixture is already captured and is immutable"
    );

    let scratch = scratch_dir();
    let db = scratch.path().join("capture.sqlite3");
    let side = scratch.path().join("capture.vec");
    {
        let storage = sqlite_storage(&db.to_string_lossy());
        open_schema(&storage);
        let store = VectorStore::new(storage, Some(side.clone()));
        // Cross-call: v1 becomes resident and reaches the sidecar in one
        // immediate call, then v2 of the same logical position arrives in a
        // second immediate call.
        store.add_payloads(&[versioned_v1()]).expect("call 1: v1");
        store.add_payloads(&[versioned_v2()]).expect("call 2: v2");
    }
    // The copy must be the whole database: no WAL or shared-memory file may
    // remain beside it after the connection closes.
    for suffix in ["-wal", "-shm"] {
        let leftover = scratch.path().join(format!("capture.sqlite3{suffix}"));
        assert!(
            !leftover.exists(),
            "{} left behind; the captured database would be incomplete",
            leftover.display()
        );
    }
    std::fs::copy(&side, &vec_dst).expect("copy sidecar fixture");
    std::fs::copy(&db, &db_dst).expect("copy database fixture");
}

#[test]
fn old_code_same_batch_sidecar_rebuilds_on_reopen() {
    let fixture_dir = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../Tests/Fixtures/bulk_ingest"));
    for stem in ["swift_same_batch_5.0.1", "rust_cross_call_ghost_5.0.1"] {
        let scratch = scratch_dir();
        let db = scratch.path().join("reopen.sqlite3");
        let side = scratch.path().join("reopen.vec");
        std::fs::copy(fixture_dir.join(format!("{stem}.sqlite3")), &db)
            .expect("copy fixture database");
        std::fs::copy(fixture_dir.join(format!("{stem}.vec")), &side)
            .expect("copy fixture sidecar");

        let (on_disk, _stamp) =
            ResidentArrayStore::read_sidecar(&side).expect("fixture sidecar must parse");
        assert_eq!(
            on_disk.live_count(),
            2,
            "{stem}: the fixture must hold the stale v1 slot beside v2; live slots on disk: {}",
            on_disk.live_count()
        );

        let storage = sqlite_storage(&db.to_string_lossy());
        upgrade_storage_layout(storage.as_ref(), Some(&mint_schema_upgrade_admission()))
            .expect("upgrade storage layout");
        open_schema(&storage);
        let reopened = VectorStore::new(storage, Some(side.clone()));
        let rebuilds_before = reopened.sidecar_rebuild_count();

        let rows = reopened.vectors_for_item("versioned").expect("table rows");
        assert_eq!(rows.len(), 1, "{stem}: the table must hold one row; got {}", rows.len());
        assert_eq!(rows[0].model_version, "2", "{stem}: the table row must be the v2 revision");

        reopened
            .find_nearest(&Engram::new(7, 0, 0, 0), "test-model", 10)
            .expect("forced index build");
        assert_eq!(
            reopened.sidecar_rebuild_count() - rebuilds_before,
            1,
            "{stem}: a sidecar with a ghost slot must be rejected and rebuilt from the table"
        );
        assert_one_live_final_revision(&reopened);
    }
}
