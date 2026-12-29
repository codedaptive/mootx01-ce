// Past 150 lines: `impl Storage for CountingStorage` forwards every `Storage` method; one impl,
// moved whole.

use std::sync::Arc;

use persistence_kit::audit_log::AuditLog;
use persistence_kit::blob_store::BlobStore;
use persistence_kit::dataset_store::DatasetStore;
use persistence_kit::inventory_snapshot::{
    InventorySnapshot, InventorySnapshotLimits, InventorySnapshotResult,
};
use persistence_kit::maintenance::{MaintenanceError, MaintenanceProgress, MaintenanceReport};
use persistence_kit::observer::StorageObserver;
use persistence_kit::row_store::RowStore;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::storage::{
    EstateConfiguration, IsolationLevel, SchemaKitRenameOutcome, Storage, StorageTransaction,
};
use persistence_kit::error::StorageResult;

use super::counting_audit::CountingAudit;
use super::counting_blobs::CountingBlobs;
use super::counting_rows::CountingRows;
use super::counting_transaction::CountingTransaction;
use super::write_log::WriteLog;

/// A forwarding `Storage` that records instrumented write attempts; see module scope.
pub struct CountingStorage {
    inner: Arc<dyn Storage>,
    log: WriteLog,
}

impl CountingStorage {
    /// Wrap `inner`. Returns the counted handle to pass to the code under test,
    /// and the log that records what that code attempted through it.
    pub fn wrap(inner: Arc<dyn Storage>) -> (Arc<dyn Storage>, WriteLog) {
        let log = WriteLog::default();
        let counted: Arc<dyn Storage> = Arc::new(CountingStorage { inner, log: log.clone() });
        (counted, log)
    }
}

impl Storage for CountingStorage {
    fn configuration(&self) -> &EstateConfiguration {
        self.inner.configuration()
    }

    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(CountingRows { inner: self.inner.row_store(), log: self.log.clone() })
    }

    fn blob_store(&self) -> Arc<dyn BlobStore> {
        Arc::new(CountingBlobs { inner: self.inner.blob_store(), log: self.log.clone() })
    }

    fn audit_log(&self) -> Arc<dyn AuditLog> {
        Arc::new(CountingAudit { inner: self.inner.audit_log(), log: self.log.clone() })
    }

    fn observer(&self) -> Arc<dyn StorageObserver> {
        self.inner.observer()
    }

    fn capture_inventory_snapshot(
        &self,
        limits: InventorySnapshotLimits,
    ) -> InventorySnapshotResult<InventorySnapshot> {
        self.inner.capture_inventory_snapshot(limits)
    }

    fn dataset_store(&self) -> StorageResult<Arc<dyn DatasetStore>> {
        // Return the backend handle unchanged; operations through it are not recorded.
        self.inner.dataset_store()
    }

    fn merge_shard(&self, shard_path: &str, copy_sql: &[String]) -> StorageResult<()> {
        self.log.record("merge_shard");
        self.inner.merge_shard(shard_path, copy_sql)
    }

    fn encryption_pending(&self) -> bool {
        self.inner.encryption_pending()
    }

    // Neither writes (the registration makes no DDL and no ledger, meta or
    // audit row; the stamp read registers the format declaration this way),
    // so neither is recorded.
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.open_existing(schema)
    }

    fn table_exists(&self, name: &str) -> StorageResult<bool> {
        self.inner.table_exists(name)
    }

    fn has_no_tables(&self) -> StorageResult<bool> { self.inner.has_no_tables() }
    fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<persistence_kit::SchemaLedgerVersion> {
        self.inner.schema_ledger_version_for(kit_id)
    }

    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.log.record(format!("open:{}", schema.kit_id));
        self.inner.open(schema)
    }

    fn close(&self) -> StorageResult<()> {
        self.log.record("close");
        self.inner.close()
    }

    fn current_schema_version(&self) -> StorageResult<i32> {
        self.inner.current_schema_version()
    }

    fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> {
        self.inner.current_schema_version_for(kit_id)
    }

    fn rename_schema_kit(
        &self,
        old_kit_id: &str,
        new_kit_id: &str,
    ) -> StorageResult<SchemaKitRenameOutcome> {
        self.log.record(format!("rename_schema_kit:{old_kit_id}->{new_kit_id}"));
        self.inner.rename_schema_kit(old_kit_id, new_kit_id)
    }

    fn schema_ladder_base(&self) -> Option<persistence_kit::SchemaLadderBase<'_>> {
        self.inner.schema_ladder_base()
    }

    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.log.record(format!("migrate:{}", schema.kit_id));
        self.inner.migrate(schema)
    }

    fn transaction(
        &self,
        isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        self.log.record("transaction");
        let log = self.log.clone();
        self.inner.transaction(isolation, &mut |txn| {
            block(&CountingTransaction { inner: txn, log: log.clone() })
        })
    }

    fn with_bulk_writes(&self, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.log.record("with_bulk_writes");
        self.inner.with_bulk_writes(block)
    }

    fn with_deferred_checkpoints(
        &self,
        wal_pages: i64,
        block: &mut dyn FnMut() -> StorageResult<()>,
    ) -> StorageResult<()> {
        self.log.record("with_deferred_checkpoints");
        self.inner.with_deferred_checkpoints(wal_pages, block)
    }

    fn estimated_reclaimable_bytes(&self) -> Result<i64, MaintenanceError> {
        self.inner.estimated_reclaimable_bytes()
    }

    fn perform_maintenance(
        &self,
        progress: Option<&(dyn Fn(MaintenanceProgress) + Send + Sync)>,
        should_cancel: Option<&(dyn Fn() -> bool + Send + Sync)>,
    ) -> Result<MaintenanceReport, MaintenanceError> {
        self.log.record("perform_maintenance");
        self.inner.perform_maintenance(progress, should_cancel)
    }
}
