// codechi:test rit
use super::*;

// ── §11 Close and reopen (SQLite, second connection) ──

#[test]
fn close_and_reopen_multi_part_round_trip() {
    let (path, _scratch) = scratch_path();
    let basis = make_basis(50);

    // Write on first connection.
    {
        let s = open_storage(&path);
        let store = migrate_and_store(&s);
        store.upsert(&make_row(basis.clone(), 9)).expect("upsert");
        // `s` drops here, closing the connection.
    }

    // Read on a SECOND connection. A declaration lives on the instance that
    // registered it, so the reopened instance registers BasisStore's declaration
    // through `open_existing` before reading (S-205): no DDL, and reads decode by
    // the declared column types. The schema itself was migrated on the first
    // connection.
    let s2 = open_storage(&path);
    s2.open_existing(&BasisStore::schema_declaration())
        .expect("open_existing basis declaration");
    let store2 = BasisStore::with_chunk_limit(s2, TEST_CHUNK_LIMIT);
    let loaded = store2
        .load(MODEL_ID, MODEL_VERSION)
        .expect("load on reopen")
        .expect("basis must survive close+reopen");

    assert_eq!(
        loaded.basis, basis,
        "multi-part basis must survive close+reopen on a second, declared SQLite connection"
    );
    assert_eq!(loaded.trained_chunk_count, 9);
}
