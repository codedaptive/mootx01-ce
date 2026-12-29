//! `StorageTransaction`: the transactional view handed to a `Storage::transaction` block.

use crate::audit_log::AuditLog;
use crate::blob_store::BlobStore;
use crate::row_store::RowStore;
use std::sync::Arc;

/// The transactional view handed to a `Storage::transaction` block. Its
/// stores participate in the active transaction; the unit commits or rolls
/// back when the block returns. Observers are notified when the transaction commits.
pub trait StorageTransaction {
    fn row_store(&self) -> Arc<dyn RowStore>;
    fn blob_store(&self) -> Arc<dyn BlobStore>;
    fn audit_log(&self) -> Arc<dyn AuditLog>;
}
