// root_probe.rs: `RootProbe`, the root-handle controls behind `ProbedStorage`.

use persistence_kit::{SchemaLedgerVersion, StorageError, StorageResult, StorageRow};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;

/// Root-handle controls. Records each read made through the storage's own row handle,
/// refuses or serves reads on demand, and counts transactions. Transaction handles are
/// never wrapped, so rows a caller reads inside its own block come straight from the store.
#[derive(Default)]
pub(super) struct RootProbe {
    reads: Mutex<Vec<String>>,
    refuse_reads: AtomicBool,
    refused_table: Mutex<Option<String>>,
    canned: Mutex<Option<(String, Vec<StorageRow>)>>,
    ledger: Mutex<Option<StorageResult<SchemaLedgerVersion>>>,
    pub(super) transactions: AtomicUsize,
}

impl RootProbe {
    pub(super) fn refuse_all_reads(&self, refuse: bool) {
        self.refuse_reads.store(refuse, Ordering::SeqCst);
    }

    pub(super) fn refuse_table(&self, table: Option<&str>) {
        *self.refused_table.lock().unwrap() = table.map(str::to_string);
    }

    pub(super) fn serve(&self, table: &str, rows: Vec<StorageRow>) {
        *self.canned.lock().unwrap() = Some((table.to_string(), rows));
    }

    pub(super) fn stop_serving(&self) {
        *self.canned.lock().unwrap() = None;
    }

    pub(super) fn answer_ledger(&self, answer: Option<StorageResult<SchemaLedgerVersion>>) {
        *self.ledger.lock().unwrap() = answer;
    }

    pub(super) fn ledger_answer(&self) -> Option<StorageResult<SchemaLedgerVersion>> {
        self.ledger.lock().unwrap().clone()
    }

    pub(super) fn read_tables(&self) -> Vec<String> {
        self.reads.lock().unwrap().clone()
    }

    pub(super) fn transaction_count(&self) -> usize {
        self.transactions.load(Ordering::SeqCst)
    }

    pub(super) fn admit_read(&self, table: &str) -> StorageResult<()> {
        self.reads.lock().unwrap().push(table.to_string());
        let refused_here = self.refused_table.lock().unwrap().as_deref() == Some(table);
        if self.refuse_reads.load(Ordering::SeqCst) || refused_here {
            return Err(StorageError::BackendUnavailable {
                reason: format!("root read of {table} refused by probe"),
            });
        }
        Ok(())
    }

    pub(super) fn canned_rows(&self, table: &str) -> Option<Vec<StorageRow>> {
        self.canned
            .lock()
            .unwrap()
            .as_ref()
            .filter(|(name, _)| name == table)
            .map(|(_, rows)| rows.clone())
    }
}
