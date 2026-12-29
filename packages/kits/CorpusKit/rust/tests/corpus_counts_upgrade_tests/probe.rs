// The probe's access log and single-fault injection.
use super::*;

// ─── Probe: access log and single-fault injection ────────────────────────────

/// The faults a test arms. Each is off until a test sets it.
#[derive(Default)]
pub(crate) struct Faults {
    /// Every read (`query`, `query_projected`, `count`, skip-corrupt forms) on this table fails.
    pub(crate) fail_reads_on: Option<String>,
    /// `delete` on this table fails before it reaches the backend.
    pub(crate) fail_deletes_on: Option<String>,
    /// The counts-table `delete` runs for real, then reports this affected count.
    pub(crate) counts_delete_reports: Option<usize>,
    /// Report success without deleting the counts row.
    pub(crate) counts_delete_leaves_row: bool,
    /// After a counts-table delete has run, the next counts-table read fails. This is
    /// the verify read the delete path makes once it has deleted.
    pub(crate) fail_counts_read_after_delete: bool,
    /// The owner block returns Ok, then the closure handed to the real backend returns Err,
    /// so the backend rolls back the writes the block made; no COMMIT is attempted.
    pub(crate) fail_late_body: bool,
}

/// One logged row-store call. `detail` carries the predicate for deletes and updates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Access {
    pub(crate) op: &'static str,
    pub(crate) table: String,
    pub(crate) detail: String,
}

#[derive(Default)]
pub(crate) struct Probe {
    pub(crate) faults: Mutex<Faults>,
    pub(crate) log: Mutex<Vec<Access>>,
    pub(crate) counts_deleted: AtomicBool,
}

impl Probe {
    pub(crate) fn record(&self, op: &'static str, table: &str, detail: String) {
        self.log.lock().expect("access log").push(Access {
            op,
            table: table.to_string(),
            detail,
        });
    }

    pub(crate) fn clear_log(&self) {
        self.log.lock().expect("access log").clear();
    }

    pub(crate) fn accesses(&self) -> Vec<Access> {
        self.log.lock().expect("access log").clone()
    }

    /// Every call that writes. A read-only operation leaves this empty.
    pub(crate) fn mutations(&self) -> Vec<Access> {
        self.accesses()
            .into_iter()
            .filter(|access| matches!(access.op, "insert" | "upsert" | "update" | "delete"))
            .collect()
    }

    pub(crate) fn set_faults(&self, change: impl FnOnce(&mut Faults)) {
        change(&mut self.faults.lock().expect("faults"));
    }

    /// `Err` when the armed read fault names this table, or when the verify read fault
    /// is armed and a counts-table delete has already run.
    pub(crate) fn read_fault(&self, table: &str) -> StorageResult<()> {
        let faults = self.faults.lock().expect("faults");
        if faults.fail_reads_on.as_deref() == Some(table) {
            return Err(injected("INJECTED_READ_FAULT"));
        }
        if table == COUNTS
            && faults.fail_counts_read_after_delete
            && self.counts_deleted.load(Ordering::SeqCst)
        {
            return Err(injected("INJECTED_VERIFY_FAULT"));
        }
        Ok(())
    }
}

pub(crate) fn injected(reason: &str) -> StorageError {
    StorageError::BackendUnavailable {
        reason: reason.to_string(),
    }
}
