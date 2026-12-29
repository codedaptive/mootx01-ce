// tap_transaction.rs: `TapTransaction`, a transaction whose row handle is tapped.

use persistence_kit::{AuditLog, BlobStore, RowStore, StorageTransaction};
use std::sync::Arc;

/// A transaction whose row handle is a tapped handle; blobs and audit come from the base transaction.
pub(super) struct TapTransaction<'a> {
    pub(super) rows: Arc<dyn RowStore>,
    pub(super) base: &'a dyn StorageTransaction,
}

impl StorageTransaction for TapTransaction<'_> {
    /// The tapped transaction row handle.
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::clone(&self.rows)
    }

    /// The base transaction's blob store.
    fn blob_store(&self) -> Arc<dyn BlobStore> {
        self.base.blob_store()
    }

    /// The base transaction's audit log.
    fn audit_log(&self) -> Arc<dyn AuditLog> {
        self.base.audit_log()
    }
}
