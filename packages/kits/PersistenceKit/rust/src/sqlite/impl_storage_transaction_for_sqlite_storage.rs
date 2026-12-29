//! `StorageTransaction for SqliteStorage`.

use super::*;

impl StorageTransaction for SqliteStorage {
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
