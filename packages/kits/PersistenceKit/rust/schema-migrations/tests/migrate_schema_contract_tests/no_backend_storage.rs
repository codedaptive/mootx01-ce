use persistence_kit::audit_log::AuditLog;
use persistence_kit::blob_store::BlobStore;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::observer::StorageObserver;
use persistence_kit::row_store::RowStore;
use persistence_kit::storage::{EstateConfiguration, IsolationLevel, SchemaKitRenameOutcome, StorageTransaction};
use persistence_kit::{SchemaDeclaration, Storage, StorageResult};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

pub(crate) struct NoBackendStorage {
    pub(crate) inner: InMemoryStorage,
    pub(crate) migrate_calls: AtomicUsize,
}

impl Storage for NoBackendStorage {
    fn configuration(&self) -> &EstateConfiguration {
        self.inner.configuration()
    }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Storage::row_store(&self.inner)
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> {
        Storage::blob_store(&self.inner)
    }
    fn audit_log(&self) -> Arc<dyn AuditLog> {
        Storage::audit_log(&self.inner)
    }
    fn observer(&self) -> Arc<dyn StorageObserver> {
        self.inner.observer()
    }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.open(schema)
    }
    fn close(&self) -> StorageResult<()> {
        self.inner.close()
    }
    fn current_schema_version(&self) -> StorageResult<i32> {
        self.inner.current_schema_version()
    }
    fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> {
        self.inner.current_schema_version_for(kit_id)
    }
    fn rename_schema_kit(&self, old_kit_id: &str, new_kit_id: &str) -> StorageResult<SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old_kit_id, new_kit_id)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.migrate_calls.fetch_add(1, Ordering::SeqCst);
        self.inner.migrate(schema)
    }
    fn transaction(
        &self,
        isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        self.inner.transaction(isolation, block)
    }
}
