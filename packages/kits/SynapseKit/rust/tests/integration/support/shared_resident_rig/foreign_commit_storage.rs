//! `ForeignCommitStorage`: the forwarding `Storage` whose observer is the
//! `GatedObserver`; a successful transaction pumps the gate, then runs the armed hook.

use super::*;

/// A forwarding `Storage` over an InMemory backend, whose observer is a `GatedObserver`.
/// A successful transaction pumps the gate, then runs the armed hook, if any. The hook runs
/// after the transaction's commit has returned, so it can act between a recovery's committed
/// read and its install.
pub(crate) struct ForeignCommitStorage {
    inner: Arc<dyn Storage>,
    pub(crate) gate: Arc<GatedObserver>,
    after_next: Mutex<Option<AfterNext>>,
    /// Successful backend transactions, counted before their post-commit hook.
    pub(crate) committed_transactions: AtomicUsize,
}

impl ForeignCommitStorage {
    pub(super) fn new(inner: Arc<dyn Storage>) -> Self {
        let gate = Arc::new(GatedObserver::new(inner.observer()));
        Self {
            inner,
            gate,
            after_next: Mutex::new(None),
            committed_transactions: AtomicUsize::new(0),
        }
    }

    /// Arms `hook` to run once, after the next storage transaction on this decorator succeeds.
    pub(crate) fn arm_after_next(&self, hook: AfterNext) {
        *self.after_next.lock().expect("hook lock") = Some(hook);
    }
}

impl Storage for ForeignCommitStorage {
    fn configuration(&self) -> &EstateConfiguration {
        self.inner.configuration()
    }

    fn encryption_pending(&self) -> bool {
        self.inner.encryption_pending()
    }

    fn row_store(&self) -> Arc<dyn RowStore> {
        self.inner.row_store()
    }

    fn blob_store(&self) -> Arc<dyn BlobStore> {
        self.inner.blob_store()
    }

    fn audit_log(&self) -> Arc<dyn AuditLog> {
        self.inner.audit_log()
    }

    fn observer(&self) -> Arc<dyn StorageObserver> {
        self.gate.clone()
    }

    fn dataset_store(&self) -> StorageResult<Arc<dyn DatasetStore>> {
        self.inner.dataset_store()
    }

    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.open(schema)
    }

    fn close(&self) -> StorageResult<()> {
        self.inner.close()
    }

    fn current_schema_version(&self) -> StorageResult<i32> {
        self.inner.current_schema_version()
    }

    fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> {
        self.inner.current_schema_version_for(kit_id)
    }

    fn table_exists(&self, name: &str) -> StorageResult<bool> {
        self.inner.table_exists(name)
    }

    fn has_no_tables(&self) -> StorageResult<bool> {
        self.inner.has_no_tables()
    }

    fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<SchemaLedgerVersion> {
        self.inner.schema_ledger_version_for(kit_id)
    }

    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.open_existing(schema)
    }

    fn rename_schema_kit(
        &self,
        old_kit_id: &str,
        new_kit_id: &str,
    ) -> StorageResult<SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old_kit_id, new_kit_id)
    }

    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.migrate(schema)
    }

    fn transaction(
        &self,
        isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        let outcome = self.inner.transaction(isolation, block);
        self.gate.pump();
        outcome?;
        self.committed_transactions.fetch_add(1, Ordering::SeqCst);
        let hook = self.after_next.lock().expect("hook lock").take();
        match hook {
            Some(hook) => hook(self),
            None => Ok(()),
        }
    }
}
