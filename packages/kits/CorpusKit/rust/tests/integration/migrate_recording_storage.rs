use std::sync::{Arc, Mutex};
use persistence_kit::{AuditLog, BlobStore, BulkWriteOptions, EstateConfiguration, IsolationLevel, RowStore,
    SchemaDeclaration, SchemaKitRenameOutcome, SchemaLedgerVersion, Storage, StorageObserver,
    StorageResult, StorageTransaction, WalCheckpointMode, WalCheckpointResult};

pub(super) struct MigrateRecordingStorage {
    base: Arc<dyn Storage>,
    pub migrations: Mutex<Vec<String>>,
    pub existing: Mutex<Vec<String>>,
}

impl MigrateRecordingStorage {
    pub fn new(base: Arc<dyn Storage>) -> Self {
        Self { base, migrations: Mutex::new(Vec::new()), existing: Mutex::new(Vec::new()) }
    }
}

impl Storage for MigrateRecordingStorage {
    fn configuration(&self) -> &EstateConfiguration { self.base.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> { self.base.row_store() }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.base.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.base.audit_log() }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.base.observer() }
    fn capture_inventory_snapshot(&self, limits: persistence_kit::InventorySnapshotLimits)
        -> persistence_kit::InventorySnapshotResult<persistence_kit::InventorySnapshot> {
        self.base.capture_inventory_snapshot(limits)
    }
    fn dataset_store(&self) -> StorageResult<Arc<dyn persistence_kit::dataset_store::DatasetStore>> {
        self.base.dataset_store()
    }
    fn merge_shard(&self, path: &str, sql: &[String]) -> StorageResult<()> { self.base.merge_shard(path, sql) }
    fn encryption_pending(&self) -> bool { self.base.encryption_pending() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.base.open(schema) }
    fn close(&self) -> StorageResult<()> { self.base.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.base.current_schema_version() }
    fn current_schema_version_for(&self, kit: &str) -> StorageResult<i32> { self.base.current_schema_version_for(kit) }
    fn schema_ledger_version_for(&self, kit: &str) -> StorageResult<SchemaLedgerVersion> {
        self.base.schema_ledger_version_for(kit)
    }
    fn table_exists(&self, name: &str) -> StorageResult<bool> { self.base.table_exists(name) }
    fn audit_table_exists(&self) -> StorageResult<bool> { self.base.audit_table_exists() }
    fn has_no_tables(&self) -> StorageResult<bool> { self.base.has_no_tables() }
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.existing.lock().unwrap().push(schema.kit_id.clone());
        self.base.open_existing(schema)
    }
    fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<SchemaKitRenameOutcome> {
        self.base.rename_schema_kit(old, new)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.migrations.lock().unwrap().push(schema.kit_id.clone());
        self.base.migrate(schema)
    }
    fn transaction(&self, isolation: IsolationLevel, block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
        self.base.transaction(isolation, block)
    }
    fn with_bulk_writes(&self, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.base.with_bulk_writes(block)
    }
    fn with_bulk_writes_options(&self, options: BulkWriteOptions, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.base.with_bulk_writes_options(options, block)
    }
    fn with_indices_dropped(&self, names: &[&str], block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.base.with_indices_dropped(names, block)
    }
    fn with_deferred_checkpoints(&self, pages: i64, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.base.with_deferred_checkpoints(pages, block)
    }
    fn checkpoint_wal(&self, mode: WalCheckpointMode) -> StorageResult<WalCheckpointResult> {
        self.base.checkpoint_wal(mode)
    }
    fn estimated_reclaimable_bytes(&self) -> Result<i64, persistence_kit::maintenance::MaintenanceError> {
        self.base.estimated_reclaimable_bytes()
    }
    fn perform_maintenance(&self, progress: Option<&(dyn Fn(persistence_kit::maintenance::MaintenanceProgress) + Send + Sync)>, cancel: Option<&(dyn Fn() -> bool + Send + Sync)>) -> Result<persistence_kit::maintenance::MaintenanceReport, persistence_kit::maintenance::MaintenanceError> {
        self.base.perform_maintenance(progress, cancel)
    }
}
