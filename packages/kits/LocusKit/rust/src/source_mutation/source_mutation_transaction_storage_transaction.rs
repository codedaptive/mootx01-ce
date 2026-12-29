use super::source_mutation_rows::SourceMutationRows;
use super::SourceMutationTransaction;
use persistence_kit::storage::StorageTransaction;
use persistence_kit::RowStore;
use std::sync::Arc;

impl StorageTransaction for SourceMutationTransaction<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> { Arc::new(SourceMutationRows { base: self.base.row_store(), session: self.session.clone(), now: self.now }) }
    fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> { self.base.blob_store() }
    fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> { self.base.audit_log() }
}
