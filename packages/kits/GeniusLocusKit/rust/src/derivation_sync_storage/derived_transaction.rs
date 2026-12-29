// derivation_sync_storage/derived_transaction.rs — DerivedTransaction, a transaction whose row store is a
// DerivedRowStore.

use super::{DerivationSyncStorage, DerivedRowStore};
use persistence_kit::*;
use std::sync::Arc;

pub(super) struct DerivedTransaction<'a> { pub(super) base: &'a dyn StorageTransaction, pub(super) owner: DerivationSyncStorage }
impl StorageTransaction for DerivedTransaction<'_> {
    fn row_store(&self)->Arc<dyn RowStore>{Arc::new(DerivedRowStore{base:self.base.row_store(),owner:self.owner.clone()})}
    fn blob_store(&self)->Arc<dyn BlobStore>{self.base.blob_store()}
    fn audit_log(&self)->Arc<dyn AuditLog>{self.base.audit_log()}
}
