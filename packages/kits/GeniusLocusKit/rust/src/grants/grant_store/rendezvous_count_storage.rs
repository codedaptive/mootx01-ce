// rendezvous_count_storage.rs — test fixture for the revoke race: a storage
// whose row store is `RendezvousCountRowStore`.

use std::sync::Arc;
use persistence_kit::storage::Storage;

use super::count_rendezvous::{CountRendezvous, RendezvousCountRowStore};

/// The storage with its row store behind `RendezvousCountRowStore`.
/// `GrantStore::revoke_at_millis` writes through `row_store()`, outside
/// any block, so the block path forwards unchanged.
pub(super) struct RendezvousCountStorage {
    pub(super) inner: Arc<dyn Storage>,
    pub(super) rendezvous: Arc<CountRendezvous>,
}

impl Storage for RendezvousCountStorage {
    fn configuration(&self) -> &persistence_kit::storage::EstateConfiguration {
        self.inner.configuration()
    }
    fn row_store(&self) -> Arc<dyn persistence_kit::row_store::RowStore> {
        Arc::new(RendezvousCountRowStore {
            inner: self.inner.row_store(),
            rendezvous: Arc::clone(&self.rendezvous),
        })
    }
    fn blob_store(&self) -> Arc<dyn persistence_kit::blob_store::BlobStore> {
        self.inner.blob_store()
    }
    fn audit_log(&self) -> Arc<dyn persistence_kit::audit_log::AuditLog> {
        self.inner.audit_log()
    }
    fn observer(&self) -> Arc<dyn persistence_kit::observer::StorageObserver> {
        self.inner.observer()
    }
    fn open(&self, schema: &persistence_kit::schema::SchemaDeclaration) -> persistence_kit::error::StorageResult<()> {
        self.inner.open(schema)
    }
    fn open_existing(&self, schema: &persistence_kit::schema::SchemaDeclaration) -> persistence_kit::error::StorageResult<()> {
        self.inner.open_existing(schema)
    }
    fn open_existing_for_upgrade(&self, schema: &persistence_kit::schema::SchemaDeclaration) -> persistence_kit::error::StorageResult<()> {
        self.inner.open_existing_for_upgrade(schema)
    }
    fn table_exists(&self, name: &str) -> persistence_kit::error::StorageResult<bool> {
        self.inner.table_exists(name)
    }
    fn has_no_tables(&self) -> persistence_kit::error::StorageResult<bool> {
        self.inner.has_no_tables()
    }
    fn schema_ledger_version_for(
        &self,
        kit_id: &str,
    ) -> persistence_kit::error::StorageResult<persistence_kit::SchemaLedgerVersion> {
        self.inner.schema_ledger_version_for(kit_id)
    }
    fn close(&self) -> persistence_kit::error::StorageResult<()> {
        self.inner.close()
    }
    fn current_schema_version(&self) -> persistence_kit::error::StorageResult<i32> {
        self.inner.current_schema_version()
    }
    fn current_schema_version_for(&self, kit_id: &str) -> persistence_kit::error::StorageResult<i32> {
        self.inner.current_schema_version_for(kit_id)
    }
    fn rename_schema_kit(
        &self,
        old_kit_id: &str,
        new_kit_id: &str,
    ) -> persistence_kit::error::StorageResult<persistence_kit::storage::SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old_kit_id, new_kit_id)
    }
    fn migrate(&self, schema: &persistence_kit::schema::SchemaDeclaration) -> persistence_kit::error::StorageResult<()> {
        self.inner.migrate(schema)
    }
    fn transaction(
        &self,
        isolation: persistence_kit::storage::IsolationLevel,
        block: &mut dyn FnMut(&dyn persistence_kit::storage::StorageTransaction) -> persistence_kit::error::StorageResult<()>,
    ) -> persistence_kit::error::StorageResult<()> {
        self.inner.transaction(isolation, block)
    }
}
