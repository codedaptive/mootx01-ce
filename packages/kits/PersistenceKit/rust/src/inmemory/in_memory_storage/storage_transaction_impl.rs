//! `impl StorageTransaction for InMemoryStorage`: the transaction view's sub-stores.

use super::InMemoryStorage;
use crate::audit_log::AuditLog;
use crate::blob_store::BlobStore;
use crate::row_store::RowStore;
use crate::storage::{Storage, StorageTransaction};
use std::sync::Arc;

impl StorageTransaction for InMemoryStorage {
    fn row_store(&self) -> Arc<dyn RowStore> {
        self.base_row_store()
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> {
        Storage::blob_store(self)
    }
    fn audit_log(&self) -> Arc<dyn AuditLog> {
        Storage::audit_log(self)
    }
}
