use super::*;

impl Storage for SensitivityFilteredStorage {
    fn configuration(&self) -> &EstateConfiguration { self.base.configuration() }
    /// The ceiling over the seam's row store.
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(CeilingRows { base: self.base.row_store(), ceiling: self.ceiling.clone() })
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.base.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.base.audit_log() }
    /// Filter every table subscription and fan retractions out to drawers outputs.
    fn observer(&self) -> Arc<dyn StorageObserver> {
        Arc::new(CeilingObserver {
            base: self.base.observer(), storage: Arc::downgrade(&self.base),
            ceiling: self.ceiling.clone(), retractions: self.retractions.clone(),
        })
    }
    fn capture_inventory_snapshot(&self, limits: InventorySnapshotLimits) -> InventorySnapshotResult<InventorySnapshot> {
        self.base.capture_inventory_snapshot(limits)
    }
    fn dataset_store(&self) -> StorageResult<Arc<dyn persistence_kit::dataset_store::DatasetStore>> {
        self.base.dataset_store()
    }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.base.open(schema) }
    fn close(&self) -> StorageResult<()> { self.base.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.base.current_schema_version() }
    fn current_schema_version_for(&self, kit: &str) -> StorageResult<i32> { self.base.current_schema_version_for(kit) }
    fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<SchemaKitRenameOutcome> {
        self.base.rename_schema_kit(old, new)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.base.migrate(schema) }
    /// Forwarded through the seam to the base: the trait default answers
    /// `FeatureGated`, which would hide the base's own answer. A catalog
    /// question about a table, not a row, so the ceiling does not apply.
    fn table_exists(&self, name: &str) -> StorageResult<bool> { self.base.table_exists(name) }
    /// Forward the database fact unchanged through the seam (LOCUSKIT_SPEC,
    /// Local operations, Catalog question): it is not an inbound row, so
    /// the sensitivity ceiling does not apply.
    fn has_no_tables(&self) -> StorageResult<bool> { self.base.has_no_tables() }
    fn schema_ladder_base(&self) -> Option<persistence_kit::SchemaLadderBase<'_>> { self.base.schema_ladder_base() }
    fn database_has_user_tables(&self) -> StorageResult<bool> { self.base.database_has_user_tables() }
    /// Forwarded through the seam to the base: the trait default answers
    /// `FeatureGated`, which would hide the base's own schema ledger (absent,
    /// or the kit's version). A catalog and ledger question, not a row, so the
    /// ceiling does not apply.
    fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<SchemaLedgerVersion> {
        self.base.schema_ledger_version_for(kit_id)
    }
    /// Forwarded through the seam to the base: the trait default refuses a
    /// read-only open with `FeatureGated`, which would hide the base's own
    /// support for it.
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.base.open_existing(schema) }
    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.base.open_existing_for_upgrade(schema) }
    /// Forwarded to the base: a shard merge copies this device's own shard
    /// file into the estate, not rows a peer sent, so the ceiling does not
    /// apply to it. Without the forward the trait default answers
    /// `FeatureGated`.
    fn merge_shard(&self, shard_path: &str, copy_sql: &[String]) -> StorageResult<()> {
        self.base.merge_shard(shard_path, copy_sql)
    }
    /// Forwarded so the base's checkpoint policy is the one suspended: a bulk
    /// write is a local bracket, not an inbound row, and the trait default would
    /// run the block without it.
    fn with_bulk_writes(&self, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.base.with_bulk_writes(block)
    }
    /// Forwarded so the base's bulk-write options (`relaxes_durability`) are
    /// the ones applied; the trait default would drop them and run the plain
    /// bracket. A bulk write is a local bracket, not an inbound row, so the
    /// ceiling does not apply.
    fn with_bulk_writes_options(&self, options: BulkWriteOptions, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.base.with_bulk_writes_options(options, block)
    }
    /// Forwarded so the base's checkpoint threshold is the one deferred; the
    /// trait default would run the block without it.
    fn with_deferred_checkpoints(&self, wal_pages: i64, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.base.with_deferred_checkpoints(wal_pages, block)
    }
    /// Forwarded through the seam so the base's write-ahead log is the one
    /// checkpointed and its row is the answer; the trait default answers
    /// `WalCheckpointResult::NO_WAL`, which would hide the base's own answer. A
    /// checkpoint acts on this device's own storage, not an inbound row, so the
    /// ceiling does not apply.
    fn checkpoint_wal(&self, mode: WalCheckpointMode) -> StorageResult<WalCheckpointResult> {
        self.base.checkpoint_wal(mode)
    }
    /// Forwarded so the base's indices are the ones dropped for the block; the
    /// trait default would run the block with them in place. The window is a
    /// local operation, not an inbound row, so the ceiling does not apply.
    fn with_indices_dropped(&self, names: &[&str], block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.base.with_indices_dropped(names, block)
    }
    /// Forwarded to the base, whose catalog holds the audit table; the trait
    /// default would answer `FeatureGated` and hide the base's answer. A
    /// catalog question, not an inbound row, so the ceiling does not apply.
    fn audit_table_exists(&self) -> StorageResult<bool> {
        self.base.audit_table_exists()
    }
    /// Forwarded to the base, which reaches the real storage through the inbound
    /// seam. The pending-encryption report describes the estate's file, not a
    /// row, so the ceiling does not apply to it. The trait default would answer
    /// `false` and hide an estate that still needs `mootx01 upgrade`.
    fn encryption_pending(&self) -> bool {
        self.base.encryption_pending()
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
    /// The block's row store is the ceiling over the seam's transaction row
    /// store (PERSISTENCEKIT_SPEC B-2a), so a sync write made inside a block
    /// passes the same refusals and rules and is written on the transaction.
    fn transaction(
        &self,
        isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        self.base.transaction(isolation, &mut |transaction| {
            block(&CeilingTransaction { base: transaction, ceiling: self.ceiling.clone() })
        })
    }
}
