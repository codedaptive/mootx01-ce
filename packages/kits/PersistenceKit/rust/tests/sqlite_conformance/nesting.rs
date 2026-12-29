// codechi:test zit
//! Transaction nesting via SAVEPOINT on SQLite.

use persistence_kit::Storage;
use uuid::Uuid;
use super::support::*;

// ─────────────────────────────────────────────────────────────────────
// Transaction nesting via SAVEPOINT.
//
// A transaction() block or an append_rows() call made while a transaction()
// block is already open on the same SQLite connection nests as a SAVEPOINT:
// a per-connection tx_depth counter in Inner drives SAVEPOINT nesting at
// depth ≥ 1, instead of a second BEGIN IMMEDIATE, which SQLite refuses with
// "cannot start a transaction within a transaction".
// ─────────────────────────────────────────────────────────────────────

#[test]
fn sqlite_nested_transaction_uses_savepoint() {
    // Verifies that a transaction() opened inside a transaction() block
    // succeeds via SAVEPOINT (depth 0→1→2→1→0) rather than failing with
    // "cannot start a transaction within a transaction": the nesting a block
    // that calls another kit's block-based write relies on.
    let storage = make_sqlite_nesting_storage();
    use persistence_kit::IsolationLevel;
    storage
        .transaction(IsolationLevel::Serializable, &mut |_outer| {
            // tx_depth = 1 here (BEGIN IMMEDIATE was issued); the nested
            // transaction must issue SAVEPOINT tx_1, not a second BEGIN.
            storage.transaction(IsolationLevel::Serializable, &mut |_inner| Ok(()))
        })
        .expect("a transaction inside transaction() must succeed via SAVEPOINT");
}

#[test]
fn sqlite_nested_append_rows_uses_savepoint() {
    // Verifies that append_rows() called inside a transaction() block
    // succeeds via SAVEPOINT. append_rows issues its own nest_begin; at
    // tx_depth = 1 (outer transaction open) it gets SAVEPOINT instead of
// a second BEGIN IMMEDIATE, which SQLite refuses inside an open transaction.
    use persistence_kit::dataset_store::DatasetSchema;
    use persistence_kit::ColumnDeclaration;

    let storage = make_sqlite_nesting_storage();
    let ds = storage.dataset_store().expect("dataset_store");
    let id = Uuid::new_v4();
    let schema = DatasetSchema {
        columns: vec![ColumnDeclaration::text("label").nullable()],
        primary_key_column: None,
    };
    ds.create_dataset(id, &schema, &[]).expect("create_dataset");

    let mut row_map = std::collections::BTreeMap::new();
    row_map.insert("label".to_string(), persistence_kit::TypedValue::Text("test".to_string()));
    let rows = vec![row_map];

    use persistence_kit::IsolationLevel;
    storage
        .transaction(IsolationLevel::Serializable, &mut |_txn| {
            // ds shares the same Inner Arc as storage. At tx_depth = 1,
            // append_rows must issue SAVEPOINT tx_1 instead of BEGIN IMMEDIATE.
            ds.append_rows(id, &rows)?;
            Ok(())
        })
        .expect("append_rows inside transaction() must succeed via SAVEPOINT");

    // Confirm the row landed: the outer transaction committed it.
    let result = ds
        .query_rows(id, None, &[], None, None, None)
        .expect("query_rows");
    assert_eq!(result.len(), 1, "row appended inside nested transaction must be visible after commit");
}
