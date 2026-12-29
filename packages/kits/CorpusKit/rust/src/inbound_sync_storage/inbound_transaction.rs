use super::InboundRows;
use crate::sync_engine_state_store::CorpusSyncEngineKind;
use persistence_kit::{AuditLog, BlobStore, RowStore, Storage, StorageTransaction};
use std::sync::Arc;

/// A transaction block's view through the seam.
pub(super) struct InboundTransaction<'a> {
    pub(super) base: &'a dyn StorageTransaction,
    /// The wrapped storage, whose shared chunk clock a stored erasure raises.
    pub(super) clocks_of: &'a Arc<dyn Storage>,
    pub(super) enabling: Option<CorpusSyncEngineKind>,
}

impl StorageTransaction for InboundTransaction<'_> {
    /// The transaction's rows under the erasure rules; the block is already one transaction.
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(InboundRows {
            base: self.base.row_store(), owner: None, clocks_of: Arc::clone(self.clocks_of),
            enabling: self.enabling, blobs: self.base.blob_store(), audit: self.base.audit_log(),
        })
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.base.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.base.audit_log() }
}
