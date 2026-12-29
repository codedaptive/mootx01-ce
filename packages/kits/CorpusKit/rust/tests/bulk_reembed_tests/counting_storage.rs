// Storage wrapper for the bulk re-embed tests that counts commits and row writes.
// Past 150 lines: one test double implementing the Storage, StorageTransaction and RowStore traits; its impls work as one, so they stay in one file.
use super::*;

// Count successful transactions once when their row store invokes a write on
// `vectors`, `iix_*`, `corpus_provider_coverage` or `corpus_index_state`.
// Exclude store-level writes and SynapseKit recovery's reads and generation/graph
// writes so background recovery cannot inflate the chunk count.
pub(crate) struct CountingStorage {
    pub(crate) inner: Arc<SqliteStorage>,
    pub(crate) reembed_commits: AtomicUsize,
}

impl Storage for CountingStorage {
    fn configuration(&self) -> &EstateConfiguration {
        self.inner.configuration()
    }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Storage::row_store(self.inner.as_ref())
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> {
        Storage::blob_store(self.inner.as_ref())
    }
    fn audit_log(&self) -> Arc<dyn AuditLog> {
        Storage::audit_log(self.inner.as_ref())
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
        self.inner.dataset_store()
    }
    fn merge_shard(&self, shard_path: &str, copy_sql: &[String]) -> StorageResult<()> {
        self.inner.merge_shard(shard_path, copy_sql)
    }
    fn encryption_pending(&self) -> bool {
        self.inner.encryption_pending()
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
    fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<SchemaLedgerVersion> {
        self.inner.schema_ledger_version_for(kit_id)
    }
    fn table_exists(&self, name: &str) -> StorageResult<bool> {
        self.inner.table_exists(name)
    }
    fn has_no_tables(&self) -> StorageResult<bool> {
        self.inner.has_no_tables()
    }
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.open_existing(schema)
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
        let wrote = Arc::new(AtomicBool::new(false));
        self.inner.transaction(isolation, &mut |tx| {
            block(&CountingTransaction { inner: tx, wrote: Arc::clone(&wrote) })
        })?;
        if wrote.load(Ordering::SeqCst) {
            self.reembed_commits.fetch_add(1, Ordering::SeqCst);
        }
        Ok(())
    }
    fn with_bulk_writes(&self, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.inner.with_bulk_writes(block)
    }
    fn with_deferred_checkpoints(
        &self,
        wal_pages: i64,
        block: &mut dyn FnMut() -> StorageResult<()>,
    ) -> StorageResult<()> {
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
        self.inner.perform_maintenance(progress, should_cancel)
    }
}

pub(crate) struct CountingTransaction<'a> {
    pub(crate) inner: &'a dyn StorageTransaction,
    pub(crate) wrote: Arc<AtomicBool>,
}

impl StorageTransaction for CountingTransaction<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(CountingRows {
            inner: self.inner.row_store(),
            wrote: Arc::clone(&self.wrote),
        })
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> {
        self.inner.blob_store()
    }
    fn audit_log(&self) -> Arc<dyn AuditLog> {
        self.inner.audit_log()
    }
}

pub(crate) struct CountingRows {
    pub(crate) inner: Arc<dyn RowStore>,
    pub(crate) wrote: Arc<AtomicBool>,
}

impl CountingRows {
    pub(crate) fn observe_write(&self, table: &str) {
        if matches!(table, "vectors" | "corpus_provider_coverage" | "corpus_index_state")
            || table.starts_with("iix_")
        {
            self.wrote.store(true, Ordering::SeqCst);
        }
    }
}

impl RowStore for CountingRows {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.observe_write(table);
        self.inner.insert(table, values)
    }
    fn upsert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        self.observe_write(table);
        self.inner.upsert(table, values, conflict_columns)
    }
    fn update(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        predicate: &StoragePredicate,
    ) -> StorageResult<usize> {
        self.observe_write(table);
        self.inner.update(table, values, predicate)
    }
    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.observe_write(table);
        self.inner.delete(table, predicate)
    }
    fn insert_sync(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.observe_write(table);
        self.inner.insert_sync(table, values)
    }
    fn upsert_sync(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        self.observe_write(table);
        self.inner.upsert_sync(table, values, conflict_columns)
    }
    fn delete_sync(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.observe_write(table);
        self.inner.delete_sync(table, predicate)
    }
    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.inner.query(table, predicate, order_by, limit, offset)
    }
    fn query_projected(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.inner.query_projected(table, columns, predicate, order_by, limit, offset)
    }
    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.inner.count(table, predicate)
    }
    fn query_skip_corrupt(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.inner.query_skip_corrupt(table, predicate, order_by, limit, offset)
    }
    fn query_projected_skip_corrupt(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.inner.query_projected_skip_corrupt(table, columns, predicate, order_by, limit, offset)
    }
}
