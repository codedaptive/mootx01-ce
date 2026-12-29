//! BlockHandleOnlyStorage: a forwarding Storage that refuses outer-handle writes while one of its blocks is open.

use super::outer_handles::{OuterBlobs, OuterGuard, OuterRows};
use crate::error::StorageResult;
use crate::observer::StorageObserver;
use crate::row_store::RowStore;
use crate::schema::SchemaDeclaration;
use crate::storage::{
    IsolationLevel, SchemaKitRenameOutcome, SchemaLedgerVersion, Storage, StorageTransaction,
};
use std::sync::Arc;

/// A forwarding `Storage` that refuses a write made through its OUTER row or
/// blob handle (`row_store()`, `blob_store()`) while one of its own
/// `transaction` blocks is open. The block's handles are the inner
/// transaction's, unchanged.
///
/// A kit whose block writes through `storage.row_store()` instead of the
/// block's `txn.row_store()` fails under this wrapper. That write is in the
/// transaction on SQLite and InMemory only because those backends hand the
/// block the storage's own handles; on PostgreSQL it runs on another pooled
/// connection, outside the transaction (PERSISTENCEKIT_SPEC B-2a). Wrap a
/// SQLite or InMemory storage in it to prove a block writes through its own
/// handle without a PostgreSQL server. Reads, and writes outside any block,
/// are forwarded unchanged; the audit log is forwarded unchecked.
pub struct BlockHandleOnlyStorage {
    inner: Arc<dyn Storage>,
    open_blocks: Arc<std::sync::atomic::AtomicUsize>,
}

impl BlockHandleOnlyStorage {
    /// Wrap `inner`, which must already be opened or be opened through this
    /// wrapper.
    pub fn new(inner: Arc<dyn Storage>) -> Self {
        BlockHandleOnlyStorage { inner, open_blocks: Arc::new(std::sync::atomic::AtomicUsize::new(0)) }
    }
}

impl Storage for BlockHandleOnlyStorage {
    fn configuration(&self) -> &crate::storage::EstateConfiguration {
        self.inner.configuration()
    }
    fn encryption_pending(&self) -> bool {
        self.inner.encryption_pending()
    }
    fn with_indices_dropped(
        &self,
        names: &[&str],
        block: &mut dyn FnMut() -> StorageResult<()>,
    ) -> StorageResult<()> {
        self.inner.with_indices_dropped(names, block)
    }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(OuterRows { inner: self.inner.row_store(), guard: OuterGuard(self.open_blocks.clone()) })
    }
    fn blob_store(&self) -> Arc<dyn crate::blob_store::BlobStore> {
        Arc::new(OuterBlobs { inner: self.inner.blob_store(), guard: OuterGuard(self.open_blocks.clone()) })
    }
    fn audit_log(&self) -> Arc<dyn crate::audit_log::AuditLog> {
        self.inner.audit_log()
    }
    fn observer(&self) -> Arc<dyn StorageObserver> {
        self.inner.observer()
    }
    fn dataset_store(&self) -> StorageResult<Arc<dyn crate::dataset_store::DatasetStore>> {
        self.inner.dataset_store()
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
    /// Forwards to the inner storage, not the trait's `FeatureGated` default.
    fn table_exists(&self, name: &str) -> StorageResult<bool> {
        self.inner.table_exists(name)
    }
    /// Forwards to the inner storage, not the trait's `FeatureGated` default.
    fn audit_table_exists(&self) -> StorageResult<bool> {
        self.inner.audit_table_exists()
    }

    /// Forwards the inner catalog fact and its errors, not the trait default.
    fn has_no_tables(&self) -> StorageResult<bool> {
        self.inner.has_no_tables()
    }
    fn schema_ladder_base(&self) -> Option<crate::storage::SchemaLadderBase<'_>> {
        self.inner.schema_ladder_base()
    }
    fn database_has_user_tables(&self) -> StorageResult<bool> {
        self.inner.database_has_user_tables()
    }
    /// Forwards to the inner storage, not the trait's `FeatureGated` default.
    fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<SchemaLedgerVersion> {
        self.inner.schema_ledger_version_for(kit_id)
    }
    /// Forwards to the inner storage, not the trait's `FeatureGated` default.
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.open_existing(schema)
    }
    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.open_existing_for_upgrade(schema)
    }
    fn rename_schema_kit(&self, old_kit_id: &str, new_kit_id: &str) -> StorageResult<SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old_kit_id, new_kit_id)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.migrate(schema)
    }


    /// The block receives the inner transaction's own handles, unchanged.
    fn transaction(
        &self,
        isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        use std::sync::atomic::Ordering;
        struct Close(Arc<std::sync::atomic::AtomicUsize>);
        impl Drop for Close {
            fn drop(&mut self) {
                self.0.fetch_sub(1, Ordering::SeqCst);
            }
        }
        self.open_blocks.fetch_add(1, Ordering::SeqCst);
        let _close = Close(self.open_blocks.clone());
        self.inner.transaction(isolation, block)
    }
}
