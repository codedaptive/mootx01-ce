//! FaultCell: the shared arm/disarm state of one table-level query fault.

use crate::error::StorageError;
use std::sync::{Arc, Mutex};

/// Shared state controlling a single table-level query fault.
///
/// `FaultCell` is `Clone`able; every clone shares the same `Arc<Mutex<...>>`
/// so the test and the `FaultingStorage` both observe the arm/disarm calls.
#[derive(Clone)]
pub struct FaultCell {
    inner: Arc<Mutex<FaultState>>,
}

struct FaultState {
    target: String,
    error: Option<StorageError>,
    /// When set, the armed fault also fires on `count` for the target table.
    /// Off by default: a status-count test proves the counts still answer
    /// while row reads fault, so `for_table` leaves `count` forwarding.
    faults_count: bool,
}

impl FaultCell {
    /// Create a disarmed cell targeting `table`.
    ///
    /// Pass a clone of this cell to `FaultingStorage::new` and hold the
    /// original in the test to arm/disarm.
    pub fn for_table(table: impl Into<String>) -> Self {
        FaultCell {
            inner: Arc::new(Mutex::new(FaultState {
                target: table.into(),
                error: None,
                faults_count: false,
            })),
        }
    }

    /// Create a disarmed cell targeting `table` whose armed fault fires on
    /// `count` as well as `query`. For a caller whose first storage step is a
    /// count keyed on an id (the grant revoke's existence check), so the
    /// injected failure still reaches it.
    pub fn for_table_including_count(table: impl Into<String>) -> Self {
        let cell = Self::for_table(table);
        cell.inner.lock().unwrap().faults_count = true;
        cell
    }

    /// Arm the cell: subsequent `query` calls for the target table return
    /// `Err(error)` instead of querying the backend.
    pub fn arm(&self, error: StorageError) {
        self.inner.lock().unwrap().error = Some(error);
    }

    /// Disarm the cell: subsequent `query` calls forward normally.
    pub fn disarm(&self) {
        self.inner.lock().unwrap().error = None;
    }

    /// If the cell is armed and `table` matches the target, returns a clone
    /// of the stored error. Returns `None` to signal "forward normally".
    pub fn try_fire(&self, table: &str) -> Option<StorageError> {
        let state = self.inner.lock().unwrap();
        if table != state.target {
            return None;
        }
        state.error.clone()
    }

    /// Whether the armed fault also fires on `count`.
    pub(super) fn counts_fault(&self) -> bool {
        self.inner.lock().unwrap().faults_count
    }
}
