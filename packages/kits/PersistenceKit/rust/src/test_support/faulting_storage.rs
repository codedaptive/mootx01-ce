//! FaultingStorage: a forwarding Storage decorator whose row store injects the armed fault; one forwarding impl, kept whole past 150 lines.

use super::faulting_transaction::FaultingTransaction;
use super::{FaultCell, FaultingRowStore};
use crate::error::StorageResult;
use crate::observer::StorageObserver;
use crate::row_store::RowStore;
use crate::schema::SchemaDeclaration;
use crate::storage::{
    IsolationLevel, SchemaKitRenameOutcome, SchemaLedgerVersion, Storage, StorageTransaction,
};
use std::sync::Arc;

/// A forwarding `Storage` decorator that injects a query fault on demand.
///
/// Every method is forwarded to the wrapped backend. The sole exception is
/// `row_store()`, which returns a `FaultingRowStore` that intercepts `query`
/// calls for the armed table.
pub struct FaultingStorage {
    inner: Arc<dyn Storage>,
    cell: FaultCell,
}

impl FaultingStorage {
    /// Wrap `inner` with a fault cell targeting a single table.
    ///
    /// - `inner`: The real storage backend (e.g. `Arc<InMemoryStorage>`).
    /// - `cell`: A `FaultCell` the caller uses to arm/disarm the fault.
    ///   `FaultingStorage` clones the cell; arm/disarm through the same
    ///   `FaultCell` instance the test holds.
    pub fn new(inner: Arc<dyn Storage>, cell: FaultCell) -> Self {
        FaultingStorage { inner, cell }
    }
}

impl Storage for FaultingStorage {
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

    fn with_bulk_writes(&self, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.inner.with_bulk_writes(block)
    }

    fn with_bulk_writes_options(
        &self,
        options: crate::BulkWriteOptions,
        block: &mut dyn FnMut() -> StorageResult<()>,
    ) -> StorageResult<()> {
        self.inner.with_bulk_writes_options(options, block)
    }

    fn with_deferred_checkpoints(
        &self,
        wal_pages: i64,
        block: &mut dyn FnMut() -> StorageResult<()>,
    ) -> StorageResult<()> {
        self.inner.with_deferred_checkpoints(wal_pages, block)
    }

    fn checkpoint_wal(
        &self,
        mode: crate::WalCheckpointMode,
    ) -> StorageResult<crate::WalCheckpointResult> {
        self.inner.checkpoint_wal(mode)
    }

    /// Returns a `FaultingRowStore` that intercepts `query` for the armed
    /// table. Writes and queries for other tables pass through unchanged.
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(FaultingRowStore::new(self.inner.row_store(), self.cell.clone()))
    }

    fn blob_store(&self) -> Arc<dyn crate::blob_store::BlobStore> {
        self.inner.blob_store()
    }

    fn audit_log(&self) -> Arc<dyn crate::audit_log::AuditLog> {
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

    fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> {
        self.inner.current_schema_version_for(kit_id)
    }

    /// Forwards to the inner storage, so a caller sees the inner answer and
    /// not the trait's `FeatureGated` default.
    fn table_exists(&self, name: &str) -> StorageResult<bool> {
        self.inner.table_exists(name)
    }

    /// Forwards to the inner storage, so a caller sees the inner answer and
    /// not the trait's `FeatureGated` default.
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

    /// Forwards to the inner storage, so a caller sees the inner answer and
    /// not the trait's `FeatureGated` default.
    fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<SchemaLedgerVersion> {
        self.inner.schema_ledger_version_for(kit_id)
    }

    /// Forwards to the inner storage, so a caller sees the inner answer and
    /// not the trait's `FeatureGated` default.
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.open_existing(schema)
    }

    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.open_existing_for_upgrade(schema)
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
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        let cell = self.cell.clone();
        self.inner.transaction(isolation, &mut |txn| {
            block(&FaultingTransaction { base: txn, cell: cell.clone() })
        })
    }
}
