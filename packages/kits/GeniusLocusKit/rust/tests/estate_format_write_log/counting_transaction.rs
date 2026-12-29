use std::sync::Arc;

use persistence_kit::audit_log::AuditLog;
use persistence_kit::blob_store::BlobStore;
use persistence_kit::row_store::RowStore;
use persistence_kit::storage::StorageTransaction;

use super::counting_audit::CountingAudit;
use super::counting_blobs::CountingBlobs;
use super::counting_rows::CountingRows;
use super::write_log::WriteLog;

/// The transaction a counted block receives: its row, blob and audit handles
/// report into the same log as the storage they came from.
pub(super) struct CountingTransaction<'a> {
    pub(super) inner: &'a dyn StorageTransaction,
    pub(super) log: WriteLog,
}

impl StorageTransaction for CountingTransaction<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(CountingRows { inner: self.inner.row_store(), log: self.log.clone() })
    }

    fn blob_store(&self) -> Arc<dyn BlobStore> {
        Arc::new(CountingBlobs { inner: self.inner.blob_store(), log: self.log.clone() })
    }

    fn audit_log(&self) -> Arc<dyn AuditLog> {
        Arc::new(CountingAudit { inner: self.inner.audit_log(), log: self.log.clone() })
    }
}
