// codechi:test zut
use super::skipping::Skipping;
use persistence_kit::{
    inmemory::InMemoryStorage, schema::SchemaDeclaration, AuditLog, BlobStore, EstateConfiguration,
    IsolationLevel, RowStore, SchemaKitRenameOutcome, Storage, StorageObserver, StorageResult,
};
use std::sync::Arc;

impl Storage for Skipping<InMemoryStorage> {
    fn configuration(&self) -> &EstateConfiguration { self.base.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(Skipping { base: self.base.row_store(), ids: self.ids })
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.base.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.base.audit_log() }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.base.observer() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.base.open(schema) }
    fn close(&self) -> StorageResult<()> { self.base.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.base.current_schema_version() }
    fn has_no_tables(&self) -> StorageResult<bool> { self.base.has_no_tables() }
    fn database_has_user_tables(&self) -> StorageResult<bool> { self.base.database_has_user_tables() }
    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.base.open_existing_for_upgrade(schema) }
    fn current_schema_version_for(&self, kit: &str) -> StorageResult<i32> { self.base.current_schema_version_for(kit) }
    fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<SchemaKitRenameOutcome> {
        self.base.rename_schema_kit(old, new)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.base.migrate(schema) }
    fn transaction(&self, isolation: IsolationLevel, block: &mut dyn FnMut(&dyn persistence_kit::StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
        self.base.transaction(isolation, block)
    }
}
