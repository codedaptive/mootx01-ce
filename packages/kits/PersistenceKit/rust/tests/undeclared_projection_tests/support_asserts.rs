//! Projected-read checks: the refusal, the declared-only rows, strict and lenient, in a transaction.

use persistence_kit::error::{StorageError, StorageResult};
use persistence_kit::{
    Column, IsolationLevel, OrderClause, RowStore, Storage, StorageRow, TypedValue,
};

use crate::common::pairs::PAIRS;

use super::support::*;

// ---------------------------------------------------------------------------
// Assertions
// ---------------------------------------------------------------------------

/// The refusal every row-store read of `COLUMNS` must return.
fn ghost() -> StorageError {
    StorageError::UndeclaredColumn { table: "items".into(), column: UNDECLARED.into() }
}

/// Ascending `items.id`: the key order every twin reads in.
fn by_id() -> [OrderClause; 1] {
    [OrderClause::ascending(Column::new("items", "id"))]
}

/// The text of a `TypedValue::Text` cell.
pub(super) fn text(row: &StorageRow, column: &str) -> String {
    match row.get(column) {
        Some(TypedValue::Text(s)) => s.clone(),
        other => panic!("column {column} reads as {other:?}"),
    }
}

/// The rows a declared-only read returns: `PAIRS`, in key order, each row
/// carrying exactly `id` and `label`.
fn assert_declared_only(rows: &[StorageRow]) {
    let got: Vec<(String, String)> = rows
        .iter()
        .map(|row| {
            let mut keys: Vec<&str> = row.values.keys().map(String::as_str).collect();
            keys.sort();
            assert_eq!(keys, vec!["id", "label"], "each row carries exactly the named columns");
            (text(row, "id"), text(row, "label"))
        })
        .collect();
    let want: Vec<(String, String)> =
        PAIRS.iter().map(|(id, l)| (id.to_string(), l.to_string())).collect();
    assert_eq!(got, want, "the rows, in key order");
}

/// `result` must be exactly the error `expected`.
pub(super) fn assert_refused<T: std::fmt::Debug>(result: StorageResult<T>, expected: StorageError) {
    assert_eq!(result.expect_err("the read must be refused"), expected);
}

/// The strict projected read of `COLUMNS` through `rows` is the refusal.
pub(super) fn strict_refused(rows: &dyn RowStore) {
    assert_refused(rows.query_projected("items", &COLUMNS, None, &by_id(), None, None), ghost());
}

/// The strict projected read of `DECLARED_ONLY` through `rows` returns `PAIRS`.
pub(super) fn strict_declared(rows: &dyn RowStore) {
    let got = rows
        .query_projected("items", &DECLARED_ONLY, None, &by_id(), None, None)
        .expect("the strict declared-only read");
    assert_declared_only(&got);
}

/// The lenient projected read of `COLUMNS` through `rows` is the refusal, for
/// the whole read.
pub(super) fn lenient_refused(rows: &dyn RowStore) {
    assert_refused(rows.query_projected_skip_corrupt("items", &COLUMNS, None, &by_id(), None, None), ghost());
}

/// The lenient projected read of `DECLARED_ONLY` through `rows` skips nothing
/// and returns `PAIRS`.
pub(super) fn lenient_declared(rows: &dyn RowStore) {
    let (got, skipped) = rows
        .query_projected_skip_corrupt("items", &DECLARED_ONLY, None, &by_id(), None, None)
        .expect("the lenient declared-only read");
    assert_eq!(skipped, 0, "nothing is skipped");
    assert_declared_only(&got);
}

/// Runs `check` on the transaction block's own row store, inside the block. The
/// block returns `Ok`, so the transaction must commit.
pub(super) fn in_transaction(storage: &dyn Storage, isolation: IsolationLevel, check: fn(&dyn RowStore)) {
    let mut ran = false;
    storage
        .transaction(isolation, &mut |txn| {
            check(txn.row_store().as_ref());
            ran = true;
            Ok(())
        })
        .expect("the block returns Ok, so the transaction commits");
    assert!(ran, "the block ran");
}
