// tap.rs: `Tap`, the shared state of the tapped storage (the twin of the Swift suite's
// TapStorage), and the faults it injects.

use crate::error::CorpusKitError;
use persistence_kit::{StorageError, StorageResult, StorageRow, TypedValue};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;

/// The shared state of the tapped storage: the operation log, the outer-handle refusal,
/// the one-table read and delete faults, the returned-column rewrite and the transaction count.
#[derive(Default)]
pub(super) struct Tap {
    pub(super) events: Mutex<Vec<String>>,
    refuse_outer: AtomicBool,
    fail_read: Mutex<Option<String>>,
    pub(super) fail_delete: Mutex<Option<String>>,
    returned: Mutex<Option<(String, String, TypedValue)>>,
    /// Transactions opened on the storage. Kept apart from `events`, which tests clear
    /// mid-block, so a cleared log never hides the caller's own transaction.
    pub(super) transactions: AtomicUsize,
}

impl Tap {
    /// While set, every operation on the storage's own row handle fails; transaction handles still work.
    pub(super) fn refuse_outer(&self, refuse: bool) {
        self.refuse_outer.store(refuse, Ordering::SeqCst);
    }

    /// Reads and counts of `table` fail with `read_fault` on both handles; `None` stops the fault.
    pub(super) fn fail_read(&self, table: Option<&str>) {
        *self.fail_read.lock().unwrap() = table.map(str::to_string);
    }

    /// Deletes on `table` fail with `delete_fault` on both handles; `None` stops the fault.
    pub(super) fn fail_delete(&self, table: Option<&str>) {
        *self.fail_delete.lock().unwrap() = table.map(str::to_string);
    }

    /// Every row read from `table` on either handle returns `value` in `column`.
    pub(super) fn return_value(&self, target: Option<(&str, &str, TypedValue)>) {
        *self.returned.lock().unwrap() =
            target.map(|(table, column, value)| (table.to_string(), column.to_string(), value));
    }

    /// Empties the operation log. The transaction count is kept.
    pub(super) fn clear_events(&self) {
        self.events.lock().unwrap().clear();
    }

    /// A copy of the operation log, in order.
    pub(super) fn events(&self) -> Vec<String> {
        self.events.lock().unwrap().clone()
    }

    /// How many logged operations equal `event`.
    pub(super) fn count(&self, event: &str) -> usize {
        self.events().iter().filter(|seen| seen.as_str() == event).count()
    }

    /// How many logged operations start with `prefix`.
    pub(super) fn with_prefix(&self, prefix: &str) -> usize {
        self.events().iter().filter(|seen| seen.starts_with(prefix)).count()
    }

    /// Transactions opened on the storage since the tap was made.
    pub(super) fn transactions(&self) -> usize {
        self.transactions.load(Ordering::SeqCst)
    }

    /// Logs `operation`, then refuses it when it is on the outer handle and the refusal is set.
    pub(super) fn admit(&self, outer: bool, operation: String) -> StorageResult<()> {
        self.events.lock().unwrap().push(operation.clone());
        if outer && self.refuse_outer.load(Ordering::SeqCst) {
            return Err(StorageError::BackendUnavailable {
                reason: format!("outer handle refused {operation}"),
            });
        }
        Ok(())
    }

    /// Logs a read or count of `table`, then applies the outer refusal and the read fault.
    pub(super) fn admit_read(&self, outer: bool, operation: &str, table: &str) -> StorageResult<()> {
        self.admit(outer, format!("{operation} {table}"))?;
        if self.fail_read.lock().unwrap().as_deref() == Some(table) {
            return Err(read_fault(table));
        }
        Ok(())
    }

    /// Overwrites the rewrite column in every row read from the rewrite table; other reads pass unchanged.
    pub(super) fn rewrite(&self, table: &str, mut rows: Vec<StorageRow>) -> Vec<StorageRow> {
        if let Some((target, column, value)) = self.returned.lock().unwrap().as_ref() {
            if target == table {
                for row in &mut rows {
                    row.values.insert(column.clone(), value.clone());
                }
            }
        }
        rows
    }
}

/// The storage error the tap returns for a read fault on `table`.
pub(super) fn read_fault(table: &str) -> StorageError {
    StorageError::BackendUnavailable { reason: format!("injected read fault on {table}") }
}

/// The storage error the tap returns for a delete fault on `table`.
pub(super) fn delete_fault(table: &str) -> StorageError {
    StorageError::BackendUnavailable { reason: format!("injected delete fault on {table}") }
}

/// The error a store helper surfaces for `fault`: one `StoreUnavailable` over its text.
pub(super) fn surfaced(fault: StorageError) -> CorpusKitError {
    CorpusKitError::StoreUnavailable(fault.to_string())
}
