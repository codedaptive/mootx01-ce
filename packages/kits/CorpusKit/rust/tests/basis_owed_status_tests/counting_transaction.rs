use super::*;

pub(crate) struct CountingTransaction<'a> {
    pub(crate) inner: &'a dyn StorageTransaction,
    pub(crate) counters: Arc<ReadCounters>,
}

impl StorageTransaction for CountingTransaction<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(CountingRowStore {
            inner: self.inner.row_store(),
            counters: Arc::clone(&self.counters),
        })
    }
    fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> {
        self.inner.blob_store()
    }
    fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> {
        self.inner.audit_log()
    }
}
