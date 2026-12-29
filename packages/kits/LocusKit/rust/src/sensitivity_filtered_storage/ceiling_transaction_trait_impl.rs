use super::*;

impl StorageTransaction for CeilingTransaction<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(CeilingRows { base: self.base.row_store(), ceiling: self.ceiling.clone() })
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.base.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.base.audit_log() }
}
