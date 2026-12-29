use super::*;

impl StorageTransaction for InboundTransaction<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(InboundRows { base: self.base.row_store(), audit: self.base.audit_log(),
            scope: InboundScope::Transaction(self.ledger.clone()), now: self.now.clone() })
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.base.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.base.audit_log() }
}
