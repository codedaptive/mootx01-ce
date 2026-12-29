use std::sync::Arc;

use persistence_kit::audit_log::AuditLog;
use persistence_kit::blob_store::BlobStore;
use persistence_kit::error::{StorageError, StorageResult};
use persistence_kit::observer::StorageObserver;
use persistence_kit::row_store::RowStore;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::storage::{
    EstateConfiguration, IsolationLevel, SchemaKitRenameOutcome, SchemaLedgerVersion, Storage,
    StorageTransaction,
};

pub(super) struct FailingStorage(pub(super) EstateConfiguration);

fn injected() -> StorageError {
    StorageError::BackendUnavailable { reason: "injected".into() }
}

impl Storage for FailingStorage {
    fn configuration(&self) -> &EstateConfiguration { &self.0 }
    fn row_store(&self) -> Arc<dyn RowStore> { panic!("unexpected row_store") }
    fn blob_store(&self) -> Arc<dyn BlobStore> { panic!("unexpected blob_store") }
    fn audit_log(&self) -> Arc<dyn AuditLog> { panic!("unexpected audit_log") }
    fn observer(&self) -> Arc<dyn StorageObserver> { panic!("unexpected observer") }
    fn open(&self, _: &SchemaDeclaration) -> StorageResult<()> { Err(injected()) }
    fn close(&self) -> StorageResult<()> { Err(injected()) }
    fn current_schema_version(&self) -> StorageResult<i32> { Err(injected()) }
    fn current_schema_version_for(&self, _: &str) -> StorageResult<i32> { Err(injected()) }
    fn has_no_tables(&self) -> StorageResult<bool> { Err(injected()) }
    fn schema_ledger_version_for(&self, _: &str) -> StorageResult<SchemaLedgerVersion> {
        Err(injected())
    }
    fn rename_schema_kit(&self, _: &str, _: &str) -> StorageResult<SchemaKitRenameOutcome> {
        Err(injected())
    }
    fn migrate(&self, _: &SchemaDeclaration) -> StorageResult<()> { Err(injected()) }
    fn transaction(
        &self,
        _: IsolationLevel,
        _: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> { Err(injected()) }
}
