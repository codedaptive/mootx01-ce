// codechi:test rit
use super::*;

// ── §4 Upsert replaces all parts (no orphans from smaller new basis) ──

#[test]
fn upsert_replaces_all_parts() {
    let (path, _scratch) = scratch_path();
    let storage = open_storage(&path);
    let store = migrate_and_store(&storage);

    // First upsert: 50 bytes → 4 parts.
    store.upsert(&make_row(make_basis(50), 5)).expect("upsert-1");

    // Second upsert for the SAME key: 20 bytes → 2 parts.
    let new_basis = make_basis(20);
    store
        .upsert(&PersistedBasis {
            model_id: MODEL_ID.to_string(),
            model_version: MODEL_VERSION.to_string(),
            basis: new_basis.clone(),
            trained_at_secs: NOW_SECS + 60,
            trained_chunk_count: 8,
        })
        .expect("upsert-2");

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
    assert_eq!(
        rows.len(), 2,
        "second upsert (20 bytes) must replace 4-part old basis with 2 new rows"
    );

    let loaded = store
        .load(MODEL_ID, MODEL_VERSION)
        .expect("load")
        .expect("basis must exist");
    assert_eq!(loaded.basis, new_basis, "loaded basis must equal the new basis");
    assert_eq!(loaded.trained_chunk_count, 8);
}

// ── §5 Upsert from N to M parts (larger new basis) ──

#[test]
fn upsert_from_small_to_large() {
    let (path, _scratch) = scratch_path();
    let storage = open_storage(&path);
    let store = migrate_and_store(&storage);

    // First upsert: 20 bytes → 2 parts.
    store.upsert(&make_row(make_basis(20), 2)).expect("upsert-1");

    // Second upsert: 50 bytes → 4 parts.
    let large_basis = make_basis(50);
    store
        .upsert(&PersistedBasis {
            model_id: MODEL_ID.to_string(),
            model_version: MODEL_VERSION.to_string(),
            basis: large_basis.clone(),
            trained_at_secs: NOW_SECS + 60,
            trained_chunk_count: 10,
        })
        .expect("upsert-2");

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
    assert_eq!(rows.len(), 4, "upsert(50 bytes) after upsert(20 bytes) must produce 4 rows");

    let loaded = store.load(MODEL_ID, MODEL_VERSION).expect("load").expect("basis");
    assert_eq!(loaded.basis, large_basis);
    assert_eq!(loaded.trained_chunk_count, 10);
}

// ── §9 Transaction-scoped upsert_into ──

#[test]
fn transaction_scoped_upsert_into() {
    let (path, _scratch) = scratch_path();
    let storage = open_storage(&path);
    let store = migrate_and_store(&storage);

    // 50 bytes → 4 parts, written via the transaction-scoped variant.
    let basis = make_basis(50);
    let row = make_row(basis.clone(), 5);

    storage
        .transaction(IsolationLevel::Serializable, &mut |txn| {
            let rows = txn.row_store();
            store
                .upsert_into(&row, &rows)
                .map_err(|e| persistence_kit::StorageError::BackendError {
                    underlying: format!("{e:?}"),
                })
        })
        .expect("transaction");

    let loaded = store.load(MODEL_ID, MODEL_VERSION).expect("load").expect("basis");
    assert_eq!(
        loaded.basis, basis,
        "transaction-scoped upsert_into must produce the same multi-part result as standalone upsert"
    );
    assert_eq!(loaded.trained_chunk_count, 5);
}
