//! Setup for the row-id-key case: the dataset schema, rows, write sequence and step checks.

use persistence_kit::dataset_store::DatasetSchema;
use persistence_kit::schema::ColumnDeclaration;
use persistence_kit::types::TypedValue;
use persistence_kit::{RowStore, StorageEvent, StorageResult, TableChange};
use std::collections::BTreeMap;
use std::sync::mpsc::Receiver;
use uuid::Uuid;
use super::support::*;
use super::support_no_key::*;

/// The `row_id` values of the K-536 twin: the same UUID text as conformance
/// fixture (a). Rows r1 and r2 are named `a`; row r3 is named `b`.
pub(super) const ROW_ID_R1: &str = "11111111-1111-4111-8111-111111111111";
pub(super) const ROW_ID_R2: &str = "22222222-2222-4222-8222-222222222222";
pub(super) const ROW_ID_R3: &str = "33333333-3333-4333-8333-333333333333";

/// The dataset the twin creates: `row_id` TEXT holding UUID text, `name`, `v`, and
/// no primary-key column. The opened declaration does not name it.
pub(super) fn row_id_dataset_schema() -> DatasetSchema {
    DatasetSchema {
        columns: vec![
            ColumnDeclaration::text("row_id"),
            ColumnDeclaration::text("name"),
            ColumnDeclaration::text("v"),
        ],
        primary_key_column: None,
    }
}

/// One twin row: `row_id` as UUID text, `name`, and `v` set to `x`.
pub(super) fn row_id_row(row_id: &str, name: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("row_id".to_string(), TypedValue::Text(row_id.to_string())),
        ("name".to_string(), TypedValue::Text(name.to_string())),
        ("v".to_string(), TypedValue::Text("x".to_string())),
    ])
}

/// The twin's write sequence through one row store: an update of v where name = a,
/// a delete where name = b, a delete where name = a, then the remaining row count.
pub(super) fn row_id_write_sequence(rows: &dyn RowStore, table: &str) -> StorageResult<NoKeyCounts> {
    let updated = rows.update(
        table,
        BTreeMap::from([("v".to_string(), TypedValue::Text("z".to_string()))]),
        &name_eq(table, "a"),
    )?;
    let deleted_b = rows.delete(table, &name_eq(table, "b"))?;
    let deleted_a = rows.delete(table, &name_eq(table, "a"))?;
    let remaining = rows.count(table, None)?;
    Ok(NoKeyCounts {
        updated,
        deleted_b,
        deleted_a,
        remaining,
    })
}

/// The UUID a `ROW_ID_*` constant holds.
pub(super) fn row_uuid(text: &str) -> Uuid {
    Uuid::parse_str(text).expect("ROW_ID_* constants are UUID text")
}

/// Collects up to `expected` changes from `rx`. Each wait is bounded by
/// RECV_TIMEOUT, and the first timeout or disconnect ends collection. The bound
/// elapses only when a change is missing, so a green run does not wait.
pub(super) fn recv_changes(rx: &Receiver<TableChange>, expected: usize) -> Vec<TableChange> {
    let mut changes = Vec::new();
    while changes.len() < expected {
        match rx.recv_timeout(RECV_TIMEOUT) {
            Ok(change) => changes.push(change),
            Err(_) => break,
        }
    }
    changes
}

/// Records a failure when `changes[range]` is not the expected (event, key) pairs
/// for the statement `step`. Both sides are sorted, so the order the server returned
/// one statement's rows in does not matter. A missing change shows as a shorter `got`.
pub(super) fn check_step(
    failures: &mut Vec<String>,
    label: &str,
    step: &str,
    changes: &[TableChange],
    range: std::ops::Range<usize>,
    expected: &[(StorageEvent, Uuid)],
) {
    let start = range.start.min(changes.len());
    let end = range.end.min(changes.len());
    let mut got: Vec<(StorageEvent, Option<Uuid>)> = changes[start..end]
        .iter()
        .map(|change| (change.event, change.row_key))
        .collect();
    let mut want: Vec<(StorageEvent, Option<Uuid>)> = expected
        .iter()
        .map(|(event, key)| (*event, Some(*key)))
        .collect();
    got.sort();
    want.sort();
    if got != want {
        failures.push(format!("{label}: {step}: expected changes {want:?}, got {got:?}"));
    }
}

/// The text of a caught panic payload, or a placeholder for a non-string payload.
pub(super) fn panic_text(error: &(dyn std::any::Any + Send)) -> &str {
    error
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| error.downcast_ref::<&str>().copied())
        .unwrap_or("non-string panic")
}
