// codechi:test rit
use super::*;

// ── §1 Single-part round-trip ──

#[test]
fn single_part_round_trip() {
    let (path, _scratch) = scratch_path();
    let storage = open_storage(&path);
    let store = migrate_and_store(&storage);

    // 10 bytes < TEST_CHUNK_LIMIT (16) → exactly one part row.
    let basis = make_basis(10);
    let row = make_row(basis.clone(), 3);
    store.upsert(&row).expect("upsert");

    let loaded = store
        .load(MODEL_ID, MODEL_VERSION)
        .expect("load")
        .expect("basis must exist");
    assert_eq!(loaded.basis, basis, "single-part basis must round-trip byte-for-byte");
    assert_eq!(loaded.trained_chunk_count, 3);
    assert_eq!(loaded.trained_at_secs, NOW_SECS);
    // On disk the stamp is the ISO8601 text of NOW_SECS (2025), not of
    // NOW_SECS read as milliseconds (January 1970): the row store renders
    // `Timestamp` from milliseconds, so the store writes seconds * 1000.
    let rows = storage
        .row_store()
        .query("corpus_provider_basis", None, &[], Some(1), None)
        .expect("query");
    let stamp = match rows[0].get("trained_at") {
        Some(persistence_kit::TypedValue::Timestamp(ms)) => *ms / 1000,
        Some(persistence_kit::TypedValue::Text(text)) => {
            assert!(text.starts_with("2025-"), "stored stamp {text} is not the trained date");
            NOW_SECS
        }
        other => panic!("unexpected trained_at value {other:?}"),
    };
    assert_eq!(stamp, NOW_SECS);
}

// ── §2 Multi-part round-trip ──

#[test]
fn multi_part_round_trip() {
    let (path, _scratch) = scratch_path();
    let storage = open_storage(&path);
    let store = migrate_and_store(&storage);

    // 50 bytes > TEST_CHUNK_LIMIT (16) → 4 parts: [16, 16, 16, 2].
    let basis = make_basis(50);
    let row = make_row(basis.clone(), 7);
    store.upsert(&row).expect("upsert");

    let loaded = store
        .load(MODEL_ID, MODEL_VERSION)
        .expect("load")
        .expect("basis must exist");
    assert_eq!(loaded.basis, basis, "multi-part basis must reassemble byte-for-byte");
    assert_eq!(loaded.trained_chunk_count, 7);
}

// ── §3 Part-count correctness ──

#[test]
fn part_count_is_correct() {
    let (path, _scratch) = scratch_path();
    let storage = open_storage(&path);
    let store = migrate_and_store(&storage);

    // 48 bytes / 16 bytes per chunk = exactly 3 parts.
    let row = make_row(make_basis(48), 1);
    store.upsert(&row).expect("upsert");

    // Count the rows directly to verify the part structure.
    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Eq(
            Column::new("corpus_provider_basis", "model_id"),
            TypedValue::Text(MODEL_ID.to_string()),
        ),
        StoragePredicate::Eq(
            Column::new("corpus_provider_basis", "model_version"),
            TypedValue::Text(MODEL_VERSION.to_string()),
        ),
    ]);
    let order_by = [OrderClause::ascending(Column::new("corpus_provider_basis", "part_index"))];
    let rows = storage
        .row_store()
        .query("corpus_provider_basis", Some(&predicate), &order_by, None, None)
        .expect("query");

    assert_eq!(rows.len(), 3, "48 bytes / 16 bytes per chunk must produce exactly 3 rows");

    // Verify part_index sequence is 0, 1, 2.
    for (expected_idx, row) in rows.iter().enumerate() {
        match row.get("part_index") {
            Some(TypedValue::Int(idx)) => {
                assert_eq!(
                    *idx, expected_idx as i64,
                    "part_index on row {} must equal {}, got {}",
                    expected_idx, expected_idx, idx
                );
            }
            other => panic!(
                "part_index on row {} must be Int, got {:?}",
                expected_idx, other
            ),
        }
    }
}

// ── §8 Empty basis ──

#[test]
fn empty_basis_round_trip() {
    let (path, _scratch) = scratch_path();
    let storage = open_storage(&path);
    let store = migrate_and_store(&storage);

    store.upsert(&make_row(Vec::new(), 0)).expect("upsert empty");

    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Eq(
            Column::new("corpus_provider_basis", "model_id"),
            TypedValue::Text(MODEL_ID.to_string()),
        ),
        StoragePredicate::Eq(
            Column::new("corpus_provider_basis", "model_version"),
            TypedValue::Text(MODEL_VERSION.to_string()),
        ),
    ]);
    let rows = storage
        .row_store()
        .query("corpus_provider_basis", Some(&predicate), &[], None, None)
        .expect("query");
    assert_eq!(rows.len(), 1, "empty basis must produce exactly one row (part_index 0)");

    let loaded = store.load(MODEL_ID, MODEL_VERSION).expect("load").expect("basis");
    assert!(loaded.basis.is_empty(), "empty basis must round-trip as an empty Vec");
}
