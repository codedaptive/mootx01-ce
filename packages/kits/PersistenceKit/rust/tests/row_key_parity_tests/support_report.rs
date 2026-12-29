//! Failure recording, the write path, and the change stream the checks read.

use persistence_kit::{
    IsolationLevel, RowStore, Storage, StorageEvent, StorageResult, StorageTransaction, TableChange,
};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::sync::mpsc::Receiver;
use uuid::Uuid;

use super::support::*;
use super::support_targets::*;

/// Records a failure when `result` is an error, and returns the value otherwise.
/// Every write in these checks goes through here so the run keeps going.
pub(super) fn ok<T>(failures: &mut Vec<String>, what: &str, result: StorageResult<T>) -> Option<T> {
    match result {
        Ok(value) => Some(value),
        Err(error) => {
            failures.push(format!("{what}: failed: {error}"));
            None
        }
    }
}

/// Records a failure unless `got` equals `want`.
pub(super) fn expect_eq<T: PartialEq + std::fmt::Debug>(
    failures: &mut Vec<String>,
    what: &str,
    got: T,
    want: T,
) {
    if got != want {
        failures.push(format!("{what}: expected {want:?}, got {got:?}"));
    }
}

/// Records a failure unless `got` and `want` hold the same changes in delivery order.
pub(super) fn expect_changes(
    failures: &mut Vec<String>,
    what: &str,
    got: &[(StorageEvent, Option<Uuid>)],
    want: &[(StorageEvent, Option<Uuid>)],
) {
    if got != want {
        failures.push(format!("{what}: expected changes {want:?}, got {got:?}"));
    }
}

/// Runs `op` against the row store of `path`. A transaction runs `op` in a block of
/// its own, which commits, so a write on that path is committed before it returns.
pub(super) fn in_path<T>(
    storage: &dyn Storage,
    path: Path,
    op: impl Fn(&dyn RowStore) -> StorageResult<T>,
) -> StorageResult<T> {
    match path {
        Path::Pooled => op(&*storage.row_store()),
        Path::Transaction => {
            // A failed write returns its error from the block, so the transaction rolls back.
            let out: RefCell<Option<T>> = RefCell::new(None);
            storage.transaction(
                IsolationLevel::ReadCommitted,
                &mut |tx: &dyn StorageTransaction| -> StorageResult<()> {
                    let value = op(&*tx.row_store())?;
                    *out.borrow_mut() = Some(value);
                    Ok(())
                },
            )?;
            Ok(out.into_inner().expect("the transaction block ran"))
        }
    }
}

/// The changes `rx` delivers after the writes under test returned, as (event, row
/// key), in delivery order. Waits up to CHANGE_WAIT for each of the `expected`
/// changes, then takes whatever else is already pending, so an extra change shows.
pub(super) fn changes_after(rx: &Receiver<TableChange>, expected: usize) -> Vec<(StorageEvent, Option<Uuid>)> {
    let mut seen = Vec::new();
    while seen.len() < expected {
        match rx.recv_timeout(CHANGE_WAIT) {
            Ok(change) => seen.push((change.event, change.row_key)),
            Err(_) => break,
        }
    }
    seen.extend(rx.try_iter().map(|change| (change.event, change.row_key)));
    seen
}

/// The events every check observes.
pub(super) fn all_events() -> BTreeSet<StorageEvent> {
    BTreeSet::from([StorageEvent::Insert, StorageEvent::Update, StorageEvent::Delete])
}

/// Closes `storage`, recording a failure if the close fails.
pub(super) fn close(storage: &dyn Storage, label: &str, failures: &mut Vec<String>) {
    if let Err(error) = storage.close() {
        failures.push(format!("{label}: close: {error}"));
    }
}

/// Fails the test with every recorded check, one per line. Passes when none.
pub(super) fn report(failures: &[String]) {
    assert!(
        failures.is_empty(),
        "row-key parity: {} failed check(s):\n  {}",
        failures.len(),
        failures.join("\n  ")
    );
}
