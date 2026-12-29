// derivation_sync_storage/storage.rs — the Storage impl of DerivationSyncStorage: the row store,
// observer and transaction wrappers, every other call forwarded to the base.

use super::{DerivationSyncStorage, DerivedObserver, DerivedRowStore, DerivedTransaction};
use persistence_kit::*;
use std::sync::Arc;

impl Storage for DerivationSyncStorage {
    fn configuration(&self) -> &EstateConfiguration { self.inner.base.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> { Arc::new(DerivedRowStore { base:self.inner.base.row_store(),owner:self.clone() }) }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.inner.base.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.inner.base.audit_log() }
    fn observer(&self) -> Arc<dyn StorageObserver> {
        Arc::new(DerivedObserver { base:self.inner.base.observer(),owner:Arc::downgrade(&self.inner),
            reporter:self.inner.reporter.clone() })
    }
    fn dataset_store(&self) -> StorageResult<Arc<dyn persistence_kit::dataset_store::DatasetStore>> { self.inner.base.dataset_store() }
    fn open(&self,schema:&SchemaDeclaration) -> StorageResult<()> { self.inner.base.open(schema) }
    fn close(&self) -> StorageResult<()> { self.inner.base.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.inner.base.current_schema_version() }
    fn current_schema_version_for(&self,kit:&str) -> StorageResult<i32> { self.inner.base.current_schema_version_for(kit) }
    fn rename_schema_kit(&self,old:&str,new:&str) -> StorageResult<SchemaKitRenameOutcome> { self.inner.base.rename_schema_kit(old,new) }
    fn migrate(&self,schema:&SchemaDeclaration) -> StorageResult<()> { self.inner.base.migrate(schema) }
    fn schema_ladder_base(&self) -> Option<SchemaLadderBase<'_>> { self.inner.base.schema_ladder_base() }
    fn open_existing(&self,schema:&SchemaDeclaration) -> StorageResult<()> { self.inner.base.open_existing(schema) }
    fn open_existing_for_upgrade(&self,schema:&SchemaDeclaration) -> StorageResult<()> { self.inner.base.open_existing_for_upgrade(schema) }
    /// Forwarded so the answer is the base's catalog lookup; the trait default
    /// answers `FeatureGated { "tableExists" }`.
    fn table_exists(&self,name:&str) -> StorageResult<bool> { self.inner.base.table_exists(name) }
    /// Forwarded so the answer is the base's catalog lookup; the trait default
    /// answers `FeatureGated { "auditTableExists" }`.
    fn audit_table_exists(&self) -> StorageResult<bool> { self.inner.base.audit_table_exists() }
    /// Forwarded so callers receive the base's no-tables fact or error unchanged,
    /// not the trait's `FeatureGated` default.
    fn has_no_tables(&self) -> StorageResult<bool> { self.inner.base.has_no_tables() }
    fn database_has_user_tables(&self) -> StorageResult<bool> { self.inner.base.database_has_user_tables() }
    /// Forwarded so the answer is the base's ledger read (`Absent` or
    /// `Version(n)`); the trait default answers
    /// `FeatureGated { "schemaLedgerVersion" }`.
    fn schema_ledger_version_for(&self,kit:&str) -> StorageResult<SchemaLedgerVersion> { self.inner.base.schema_ledger_version_for(kit) }
    /// Forwarded to the base: a shard merge copies this device's own shard
    /// file into the estate (PersistenceKit `Storage::merge_shard`; the Corpus
    /// sharded import), not rows a peer sent or rows leaving the
    /// device, so the outbound source rules do not apply to it. Without the
    /// forward the trait default answers `FeatureGated`.
    fn merge_shard(&self,shard_path:&str,copy_sql:&[String]) -> StorageResult<()> {
        self.inner.base.merge_shard(shard_path,copy_sql)
    }
    /// Forwarded so an estate opened plaintext beside its key still reports
    /// "encryption pending" through this wrapper (PersistenceKit ruling R-40);
    /// the trait default answers false.
    fn encryption_pending(&self) -> bool { self.inner.base.encryption_pending() }
    /// Forwarded so the estimate is the wrapped backend's; the trait default
    /// answers 0 for every backend.
    fn estimated_reclaimable_bytes(&self) -> Result<i64,persistence_kit::maintenance::MaintenanceError> {
        self.inner.base.estimated_reclaimable_bytes()
    }
    /// Forwarded so the wrapped backend runs its own pass (SQLite: WAL
    /// checkpoint and VACUUM) with the caller's progress and cancel probes;
    /// the trait default returns the "unsupported" no-op report.
    fn perform_maintenance(
        &self,
        progress: Option<&(dyn Fn(persistence_kit::maintenance::MaintenanceProgress) + Send + Sync)>,
        should_cancel: Option<&(dyn Fn() -> bool + Send + Sync)>,
    ) -> Result<persistence_kit::maintenance::MaintenanceReport,persistence_kit::maintenance::MaintenanceError> {
        self.inner.base.perform_maintenance(progress,should_cancel)
    }
    fn transaction(&self,isolation:IsolationLevel,block:&mut dyn FnMut(&dyn StorageTransaction)->StorageResult<()>) -> StorageResult<()> {
        self.inner.base.transaction(isolation,&mut |transaction| {
            block(&DerivedTransaction { base:transaction,owner:self.clone() })
        })
    }
    /// Forwarded so the wrapped backend's checkpoint policy is the one
    /// suspended; the trait default would silently skip the bracket.
    fn with_bulk_writes(&self,block:&mut dyn FnMut()->StorageResult<()>) -> StorageResult<()> {
        self.inner.base.with_bulk_writes(block)
    }
    /// Forwarded so the caller's options reach the wrapped backend; the trait
    /// default would drop them and run the plain bracket.
    fn with_bulk_writes_options(&self,options:BulkWriteOptions,block:&mut dyn FnMut()->StorageResult<()>) -> StorageResult<()> {
        self.inner.base.with_bulk_writes_options(options,block)
    }
    /// Forwarded so the wrapped backend's index window runs with the caller's
    /// names; the trait default would run the block with the indices kept and
    /// no name checked.
    fn with_indices_dropped(&self,names:&[&str],block:&mut dyn FnMut()->StorageResult<()>) -> StorageResult<()> {
        self.inner.base.with_indices_dropped(names,block)
    }
    /// Forwarded so the wrapped backend's checkpoint threshold is the one
    /// deferred; the trait default would silently skip the bracket.
    fn with_deferred_checkpoints(&self,wal_pages:i64,block:&mut dyn FnMut()->StorageResult<()>) -> StorageResult<()> {
        self.inner.base.with_deferred_checkpoints(wal_pages,block)
    }
    /// Forwarded so the wrapped backend runs its own checkpoint and the caller
    /// gets its result; the trait default answers `WalCheckpointResult::NO_WAL`.
    fn checkpoint_wal(&self,mode:WalCheckpointMode) -> StorageResult<WalCheckpointResult> {
        self.inner.base.checkpoint_wal(mode)
    }
    fn capture_inventory_snapshot(&self,limits:InventorySnapshotLimits) -> InventorySnapshotResult<InventorySnapshot> {
        self.inner.base.capture_inventory_snapshot(limits)
    }
}
