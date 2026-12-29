//! `MinimalConformer`: a `Storage` that implements only the required members.

use std::sync::Arc;
use persistence_kit::audit_log::AuditLog;
use persistence_kit::blob_store::BlobStore;
use persistence_kit::error::StorageResult;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::observer::StorageObserver;
use persistence_kit::row_store::RowStore;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::storage::{EstateConfiguration, IsolationLevel, SchemaKitRenameOutcome};
use persistence_kit::Storage;
use super::support::*;

/// A `Storage` that implements only the required members. Each one forwards to
/// an InMemory store. `table_exists`, `audit_table_exists` and `open_existing` are left to the trait
/// defaults, so this is the shape of a conformer that implements only the required
/// members. `open_existing_tests/trait_default.rs` reuses it.
pub(crate) struct MinimalConformer {
    inner: InMemoryStorage,
}

impl MinimalConformer {
    pub(crate) fn new() -> Self {
        MinimalConformer { inner: inmemory() }
    }
}

impl Storage for MinimalConformer {
    fn configuration(&self) -> &EstateConfiguration {
        self.inner.configuration()
    }
    fn row_store(&self) -> Arc<dyn RowStore> {
        self.inner.row_store()
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> {
        self.inner.blob_store()
    }
    fn audit_log(&self) -> Arc<dyn AuditLog> {
        self.inner.audit_log()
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
    fn rename_schema_kit(
        &self,
        old_kit_id: &str,
        new_kit_id: &str,
    ) -> StorageResult<SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old_kit_id, new_kit_id)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.migrate(schema)
    }


    fn transaction(
        &self,
        isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn persistence_kit::storage::StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        self.inner.transaction(isolation, block)
    }
}
