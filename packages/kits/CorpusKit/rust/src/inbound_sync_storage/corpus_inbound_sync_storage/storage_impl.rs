//! The `Storage` impl of `CorpusInboundSyncStorage`.

use super::super::{InboundRows, InboundTransaction};
use super::CorpusInboundSyncStorage;
use persistence_kit::{
    AuditLog, BlobStore, BulkWriteOptions, EstateConfiguration, IsolationLevel, RowStore,
    SchemaDeclaration, SchemaKitRenameOutcome, SchemaLadderBase, SchemaLedgerVersion, Storage, StorageObserver,
    StorageResult, StorageTransaction, WalCheckpointMode, WalCheckpointResult,
};
use std::sync::Arc;

impl Storage for CorpusInboundSyncStorage {
    fn configuration(&self) -> &EstateConfiguration { self.base.configuration() }
    /// The base row store wrapped in the erasure rules; a direct erasure write opens its own
    /// transaction on the base storage.
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(InboundRows {
            base: self.base.row_store(),
            owner: Some(Arc::clone(&self.base)),
            clocks_of: Arc::clone(&self.base),
            enabling: self.enabling,
            blobs: self.base.blob_store(),
            audit: self.base.audit_log(),
        })
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.base.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.base.audit_log() }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.base.observer() }
    fn capture_inventory_snapshot(
        &self,
        limits: persistence_kit::InventorySnapshotLimits,
    ) -> persistence_kit::InventorySnapshotResult<persistence_kit::InventorySnapshot> {
        self.base.capture_inventory_snapshot(limits)
    }
    fn dataset_store(&self) -> StorageResult<Arc<dyn persistence_kit::dataset_store::DatasetStore>> {
        self.base.dataset_store()
    }
    /// Forwarded: a shard merge copies this device's own shard, not rows a peer sent.
    fn merge_shard(&self, shard_path: &str, copy_sql: &[String]) -> StorageResult<()> {
        self.base.merge_shard(shard_path, copy_sql)
    }
    /// Forwarded so a pending encryption of the base file stays visible.
    fn encryption_pending(&self) -> bool { self.base.encryption_pending() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.base.open(schema) }
    fn close(&self) -> StorageResult<()> { self.base.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.base.current_schema_version() }
    fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> {
        self.base.current_schema_version_for(kit_id)
    }
    fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<SchemaLedgerVersion> {
        self.base.schema_ledger_version_for(kit_id)
    }
    fn table_exists(&self, name: &str) -> StorageResult<bool> { self.base.table_exists(name) }
    fn has_no_tables(&self) -> StorageResult<bool> { self.base.has_no_tables() }
    fn schema_ladder_base(&self) -> Option<SchemaLadderBase<'_>> { self.base.schema_ladder_base() }
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.base.open_existing(schema) }
    fn rename_schema_kit(&self, old_kit_id: &str, new_kit_id: &str) -> StorageResult<SchemaKitRenameOutcome> {
        self.base.rename_schema_kit(old_kit_id, new_kit_id)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.base.migrate(schema) }
    /// The block's row store applies the rules over the transaction's own rows, so a sync
    /// write made inside a block passes the same seam and commits with the block.
    fn transaction(
        &self,
        isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        let clocks_of = &self.base;
        self.base.transaction(isolation, &mut |transaction| block(&InboundTransaction { base: transaction, clocks_of, enabling: self.enabling }))
    }
    /// Forwarded so the base's checkpoint policy is the one suspended.
    fn with_bulk_writes(&self, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.base.with_bulk_writes(block)
    }
    /// Forwarded: the trait default drops `options`, so a durability opt-in would stay durable.
    fn with_bulk_writes_options(&self, options: BulkWriteOptions, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.base.with_bulk_writes_options(options, block)
    }
    /// Forwarded: the trait default runs `block` and drops no index.
    fn with_indices_dropped(
        &self,
        names: &[&str],
        block: &mut dyn FnMut() -> StorageResult<()>,
    ) -> StorageResult<()> {
        self.base.with_indices_dropped(names, block)
    }
    /// Forwarded: the trait default answers `FeatureGated`, which would hide the base's answer.
    fn audit_table_exists(&self) -> StorageResult<bool> { self.base.audit_table_exists() }
    /// Forwarded so the base's checkpoint threshold is the one deferred.
    fn with_deferred_checkpoints(&self, wal_pages: i64, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.base.with_deferred_checkpoints(wal_pages, block)
    }
    /// Forwarded: the trait default answers `NO_WAL`, which would hide the base's checkpoint.
    fn checkpoint_wal(&self, mode: WalCheckpointMode) -> StorageResult<WalCheckpointResult> {
        self.base.checkpoint_wal(mode)
    }
    fn estimated_reclaimable_bytes(&self) -> Result<i64, persistence_kit::maintenance::MaintenanceError> {
        self.base.estimated_reclaimable_bytes()
    }
    fn perform_maintenance(
        &self,
        progress: Option<&(dyn Fn(persistence_kit::maintenance::MaintenanceProgress) + Send + Sync)>,
        should_cancel: Option<&(dyn Fn() -> bool + Send + Sync)>,
    ) -> Result<persistence_kit::maintenance::MaintenanceReport, persistence_kit::maintenance::MaintenanceError> {
        self.base.perform_maintenance(progress, should_cancel)
    }
}
