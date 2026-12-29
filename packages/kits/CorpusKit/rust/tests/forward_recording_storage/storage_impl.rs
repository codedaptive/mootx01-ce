//! `Storage` implementation for the inbound wrapper's forwarding recorder: forwarded methods push a record of the call
//! onto `calls` (or the option, index-name and audit counters); the rest delegate to the in-memory base, except `has_no_tables`, which keeps the trait default. Past 150 lines: one `impl Storage` block cannot span files.

use super::ForwardRecordingStorage;
use persistence_kit::{
    AuditLog, BlobStore, BulkWriteOptions, EstateConfiguration, IsolationLevel, RowStore,
    SchemaDeclaration, SchemaKitRenameOutcome, Storage, StorageObserver, StorageResult,
    StorageTransaction, WalCheckpointMode, WalCheckpointResult,
};
use std::sync::Arc;

impl Storage for ForwardRecordingStorage {
    fn checkpoint_wal(&self, mode: WalCheckpointMode) -> StorageResult<WalCheckpointResult> {
        self.calls.lock().unwrap().push(format!("checkpoint_wal:{mode:?}"));
        self.checkpoint_answer.clone()
    }
    fn encryption_pending(&self) -> bool {
        self.calls.lock().unwrap().push("encryption_pending".into());
        true
    }
    fn dataset_store(&self) -> StorageResult<Arc<dyn persistence_kit::dataset_store::DatasetStore>> {
        self.calls.lock().unwrap().push("dataset_store".into());
        self.inner.dataset_store()
    }
    fn capture_inventory_snapshot(&self, limits: persistence_kit::InventorySnapshotLimits)
        -> persistence_kit::InventorySnapshotResult<persistence_kit::InventorySnapshot> {
        self.calls.lock().unwrap().push(format!("capture_inventory_snapshot:{}:{}", limits.max_rows_per_table(), limits.max_serialized_bytes()));
        Err(persistence_kit::InventorySnapshotError::RowLimitExceeded { table: "sentinel".into(), limit: 7 })
    }
    fn merge_shard(&self, path: &str, sql: &[String]) -> StorageResult<()> {
        self.calls.lock().unwrap().push(format!("merge_shard:{path}:{sql:?}"));
        Ok(())
    }
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.calls.lock().unwrap().push(format!("open_existing:{}:{}:{}", schema.kit_id, schema.version, schema.tables.len()));
        Ok(())
    }
    fn table_exists(&self, name: &str) -> StorageResult<bool> {
        self.calls.lock().unwrap().push(format!("table_exists:{name}"));
        Ok(true)
    }
    fn schema_ledger_version_for(&self, kit: &str) -> StorageResult<persistence_kit::SchemaLedgerVersion> {
        self.calls.lock().unwrap().push(format!("schema_ledger_version_for:{kit}"));
        Ok(persistence_kit::SchemaLedgerVersion::Version(17))
    }
    fn current_schema_version_for(&self, kit: &str) -> StorageResult<i32> {
        self.calls.lock().unwrap().push(format!("current_schema_version_for:{kit}"));
        Ok(17)
    }
    fn with_deferred_checkpoints(&self, pages: i64, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.calls.lock().unwrap().push(format!("with_deferred_checkpoints:{pages}"));
        block()
    }
    fn estimated_reclaimable_bytes(&self) -> Result<i64, persistence_kit::maintenance::MaintenanceError> {
        self.calls.lock().unwrap().push("estimated_reclaimable_bytes".into());
        Ok(1234)
    }
    fn perform_maintenance(&self,
        progress: Option<&(dyn Fn(persistence_kit::maintenance::MaintenanceProgress) + Send + Sync)>,
        cancel: Option<&(dyn Fn() -> bool + Send + Sync)>)
        -> Result<persistence_kit::maintenance::MaintenanceReport, persistence_kit::maintenance::MaintenanceError> {
        self.calls.lock().unwrap().push(format!("perform_maintenance:{}:{}", progress.is_some(), cancel.is_some()));
        if let Some(callback) = progress {
            callback(persistence_kit::maintenance::MaintenanceProgress { phase: persistence_kit::maintenance::MaintenancePhase::Preflight, completed_phases: 0, total_phases: 1 });
        }
        if let Some(callback) = cancel { let _ = callback(); }
        Ok(persistence_kit::maintenance::MaintenanceReport::no_op("sentinel", "recorded"))
    }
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
        self.inner.transaction(isolation, block)
    }

    fn audit_table_exists(&self) -> StorageResult<bool> {
        self.audit_calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(self.audit_answer)
    }

    fn with_indices_dropped(
        &self,
        names: &[&str],
        block: &mut dyn FnMut() -> StorageResult<()>,
    ) -> StorageResult<()> {
        self.index_names
            .lock()
            .unwrap()
            .push(names.iter().map(|name| (*name).to_string()).collect());
        self.inner.with_indices_dropped(names, block)
    }

    fn with_bulk_writes(&self, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.calls.lock().unwrap().push("with_bulk_writes".into());
        self.inner.with_bulk_writes(block)
    }

    fn with_bulk_writes_options(
        &self,
        options: BulkWriteOptions,
        block: &mut dyn FnMut() -> StorageResult<()>,
    ) -> StorageResult<()> {
        self.options.lock().unwrap().push(options);
        self.inner.with_bulk_writes_options(options, block)
    }
}
