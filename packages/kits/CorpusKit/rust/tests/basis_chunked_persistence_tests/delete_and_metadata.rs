// codechi:test rit
use super::*;

// ── §6 delete_all removes all rows including multi-part bases ──

#[test]
fn delete_all_removes_multi_part_rows() {
    let (path, _scratch) = scratch_path();
    let storage = open_storage(&path);
    let store = migrate_and_store(&storage);

    store.upsert(&PersistedBasis {
        model_id: "model-a".to_string(),
        model_version: "1".to_string(),
        basis: make_basis(50),
        trained_at_secs: NOW_SECS,
        trained_chunk_count: 1,
    }).expect("upsert model-a");
    store.upsert(&PersistedBasis {
        model_id: "model-b".to_string(),
        model_version: "1".to_string(),
        basis: make_basis(32),
        trained_at_secs: NOW_SECS,
        trained_chunk_count: 1,
    }).expect("upsert model-b");

    // Verify rows exist before delete_all.
    let before = storage
        .row_store()
        .query("corpus_provider_basis", None, &[], None, None)
        .expect("query-before");
    assert!(!before.is_empty(), "precondition: rows must exist before delete_all");

    assert_eq!(storage.row_store().count("corpus_provider_basis_meta", None).expect("meta before"), 2);

    store.delete_all().expect("delete_all");
    assert_eq!(storage.row_store().count("corpus_provider_basis_meta", None).expect("meta after"), 0);

    let after = storage
        .row_store()
        .query("corpus_provider_basis", None, &[], None, None)
        .expect("query-after");
    assert!(after.is_empty(), "delete_all must remove every row including multi-part bases");

    assert!(store.load("model-a", "1").expect("load-a").is_none());
    assert!(store.load("model-b", "1").expect("load-b").is_none());
}

// ── §7 Metadata consistency across all parts ──

#[test]
fn metadata_consistent_across_parts() {
    let (path, _scratch) = scratch_path();
    let storage = open_storage(&path);
    let store = migrate_and_store(&storage);

    // 50 bytes → 4 part rows.
    store.upsert(&make_row(make_basis(50), 42)).expect("upsert");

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
    assert_eq!(rows.len(), 4);

    // All rows must carry the same trained_chunk_count.
    for (idx, row) in rows.iter().enumerate() {
        match row.get("trained_chunk_count") {
            Some(TypedValue::Int(count)) => {
                assert_eq!(*count, 42, "trained_chunk_count on row {} must equal 42, got {}", idx, count);
            }
            other => panic!("trained_chunk_count on row {} is {:?}", idx, other),
        }
    }
}
