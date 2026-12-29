//! Shared helpers of the InMemory declared-index tests: counted reads, the scan form, notices and migration hops.

use super::support::{ITEMS, KIT, Row, items_table};
use crate::inmemory::InMemoryStorage;
use crate::observer::{StorageEvent, TableChange};
use crate::predicate::StoragePredicate;
use crate::schema::{IndexDeclaration, Migration, SchemaDeclaration, SchemaOperation};
use crate::storage::Storage;
use crate::types::TypedValue;
use std::collections::BTreeSet;
use std::sync::mpsc::Receiver;

/// The rows evaluated while `f` runs, and its result.
pub(super) fn counted<T>(storage: &InMemoryStorage, f: impl FnOnce() -> T) -> (T, usize) {
    let before = storage.rows_evaluated();
    let result = f();
    (result, storage.rows_evaluated() - before)
}

pub(super) fn query_rows(storage: &InMemoryStorage, table: &str, p: &StoragePredicate) -> Vec<Row> {
    storage
        .row_store()
        .query(table, Some(p), &[], None, None)
        .expect("query")
        .into_iter()
        .map(|row| row.values)
        .collect()
}

pub(super) fn ids(rows: &[Row]) -> Vec<String> {
    rows.iter()
        .map(|row| match row.get("id") {
            Some(TypedValue::Text(id)) => id.clone(),
            other => format!("{other:?}"),
        })
        .collect()
}

/// Query `p` on `items`: the rows and how many rows were evaluated.
pub(super) fn query_counted(storage: &InMemoryStorage, p: &StoragePredicate) -> (Vec<Row>, usize) {
    counted(storage, || query_rows(storage, ITEMS, p))
}

pub(super) fn count_counted(storage: &InMemoryStorage, table: &str, p: &StoragePredicate) -> (usize, usize) {
    counted(storage, || storage.row_store().count(table, Some(p)).expect("count"))
}

pub(super) fn scan(p: &StoragePredicate) -> StoragePredicate {
    StoragePredicate::Or(vec![p.clone()])
}

pub(super) fn notices(storage: &InMemoryStorage, table: &str, event: StorageEvent) -> Receiver<TableChange> {
    storage
        .observer()
        .observe(table, BTreeSet::from([event]))
        .expect("observe")
}

pub(super) fn notice_lines(rx: &Receiver<TableChange>) -> Vec<String> {
    rx.try_iter()
        .map(|c| format!("{:?} {:?} {:?} {:?}", c.event, c.row_key, c.values, c.changed_columns.map(|s| s.into_iter().collect::<BTreeSet<_>>())))
        .collect()
}

pub(super) fn all_rows(storage: &InMemoryStorage, table: &str) -> Vec<Row> {
    storage
        .row_store()
        .query(table, None, &[], None, None)
        .expect("query all")
        .into_iter()
        .map(|row| row.values)
        .collect()
}

/// A schema hop from `from` to `from + 1` on `items` carrying `operations`,
/// declaring `indices`.
pub(super) fn hop(from: i32, operations: Vec<SchemaOperation>, indices: Vec<IndexDeclaration>) -> SchemaDeclaration {
    SchemaDeclaration::new(KIT, from + 1, vec![items_table()])
        .with_indices(indices)
        .with_migrations(vec![Migration { from_version: from, to_version: from + 1, operations }])
}
