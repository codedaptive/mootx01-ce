//! FaultingTransaction: the transaction a FaultingStorage block receives.

use super::{FaultCell, FaultingRowStore};
use crate::row_store::RowStore;
use crate::storage::StorageTransaction;
use std::sync::Arc;

/// The transaction a `FaultingStorage` block receives: a `FaultingRowStore`
/// over the inner transaction's row store, and its own blob and audit handles.
pub(super) struct FaultingTransaction<'a> {
    pub(super) base: &'a dyn StorageTransaction,
    pub(super) cell: FaultCell,
}

impl StorageTransaction for FaultingTransaction<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(FaultingRowStore::new(self.base.row_store(), self.cell.clone()))
    }
    fn blob_store(&self) -> Arc<dyn crate::blob_store::BlobStore> {
        self.base.blob_store()
    }
    fn audit_log(&self) -> Arc<dyn crate::audit_log::AuditLog> {
        self.base.audit_log()
    }
}
