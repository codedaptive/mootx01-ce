//! Shared helpers of the InMemory key-index tests: the counted delete and the comparison with the scan.

use crate::inmemory::InMemoryStorage;
use crate::observer::{StorageEvent, TableChange};
use crate::predicate::StoragePredicate;
use crate::storage::Storage;
use std::collections::BTreeSet;
use std::sync::mpsc::Receiver;

// ─────────────────────────────────────────────────────────────────
// Helpers for the visit count and the equivalence comparison
// ─────────────────────────────────────────────────────────────────

/// Deletes through the public row store. Returns the rows removed and the rows
/// the delete evaluated its predicate on.
pub(super) fn delete_counted(
    storage: &InMemoryStorage,
    table: &str,
    predicate: &StoragePredicate,
) -> (usize, usize) {
    let before = storage.rows_evaluated();
    let removed = storage
        .row_store()
        .delete(table, predicate)
        .expect("delete");
    (removed, storage.rows_evaluated() - before)
}

/// Delete notifications on `table`, from an observer subscribed before any delete.
fn delete_notices(storage: &InMemoryStorage, table: &str) -> Receiver<TableChange> {
    storage
        .observer()
        .observe(table, BTreeSet::from([StorageEvent::Delete]))
        .expect("observe deletes")
}

/// How the delete notifications of two stores are compared.
#[derive(Clone, Copy)]
pub(super) enum Notices {
    /// The key is one column whose storage key is deterministic (Text, Uuid).
    /// The delete order is the key order in both stores, so the sequences must
    /// match exactly, row keys included.
    InOrder,
    /// A keyless table, a composite key, an Int key or a NULL key. Storage slots
    /// are minted at random, so two stores remove the rows in different orders;
    /// a keyless table's or a NULL key's row keys differ as well. Compare the
    /// multiset of (event, values); the values carry the key columns.
    AsSet,
}

fn notice_lines(rx: &Receiver<TableChange>, notices: Notices) -> Vec<String> {
    rx.try_iter()
        .map(|change| match notices {
            Notices::InOrder => {
                format!("{:?} {:?} {:?}", change.event, change.row_key, change.values)
            }
            Notices::AsSet => format!("{:?} {:?}", change.event, change.values),
        })
        .collect()
}

/// The rows left in `table`, as sorted text, so that stores with minted slot keys
/// compare equal.
fn remaining_rows(storage: &InMemoryStorage, table: &str) -> Vec<String> {
    let mut lines: Vec<String> = storage
        .row_store()
        .query(table, None, &[], None, None)
        .expect("query remaining rows")
        .iter()
        .map(|row| format!("{:?}", row.values))
        .collect();
    lines.sort();
    lines
}

/// Runs a delete with `predicate` on one store and with `Or([predicate])` on an
/// identical store from `build`. Asserts that both agree on the removed count, the
/// remaining rows and the delete notifications. Returns the removed count.
pub(super) fn assert_agrees_with_scan(
    build: impl Fn() -> InMemoryStorage,
    table: &str,
    predicate: StoragePredicate,
    notices: Notices,
) -> usize {
    let indexed = build();
    let scanned = build();
    let indexed_rx = delete_notices(&indexed, table);
    let scanned_rx = delete_notices(&scanned, table);

    let indexed_removed = indexed
        .row_store()
        .delete(table, &predicate)
        .expect("indexed delete");
    let scanned_removed = scanned
        .row_store()
        .delete(table, &StoragePredicate::Or(vec![predicate]))
        .expect("scanned delete");

    assert_eq!(indexed_removed, scanned_removed, "removed count");
    assert_eq!(
        remaining_rows(&indexed, table),
        remaining_rows(&scanned, table),
        "remaining rows"
    );
    let mut indexed_lines = notice_lines(&indexed_rx, notices);
    let mut scanned_lines = notice_lines(&scanned_rx, notices);
    if matches!(notices, Notices::AsSet) {
        indexed_lines.sort();
        scanned_lines.sort();
    }
    assert_eq!(indexed_lines, scanned_lines, "delete notifications");
    indexed_removed
}
