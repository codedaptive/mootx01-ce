use persistence_kit::{AuditLog, BlobStore, RowStore, StorageTransaction};
use std::sync::Arc;

/// Owned transaction handles from the caller's transaction, not a new connection or block.
pub(super) struct TransactionHandles {
    pub(super) rows: Arc<dyn RowStore>,
    pub(super) blobs: Arc<dyn BlobStore>,
    pub(super) audit: Arc<dyn AuditLog>,
}
impl StorageTransaction for TransactionHandles {
    fn row_store(&self) -> Arc<dyn RowStore> { Arc::clone(&self.rows) }
    fn blob_store(&self) -> Arc<dyn BlobStore> { Arc::clone(&self.blobs) }
    fn audit_log(&self) -> Arc<dyn AuditLog> { Arc::clone(&self.audit) }
}
