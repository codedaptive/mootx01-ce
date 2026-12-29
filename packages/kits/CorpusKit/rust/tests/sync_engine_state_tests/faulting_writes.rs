// Storage whose writes to one armed table fail, with a log of the writes it saw.
// Past 150 lines: one test double implementing the Storage, StorageTransaction and RowStore traits; its impls work as one, so they stay in one file.
use super::*;

/// Write attempts per table, and the armed table whose writes fail with a backend fault. A
/// backend fault is an operational error for the composition, never a constraint violation.
#[derive(Default)]
pub(crate) struct WriteLog {
    pub(crate) armed: Mutex<Option<String>>,
    pub(crate) faults: AtomicUsize,
    pub(crate) attempts: Mutex<BTreeMap<String, usize>>,
    pub(crate) read_armed: Mutex<Option<String>>,
    pub(crate) read_faults: AtomicUsize,
    pub(crate) deletes: Mutex<Vec<(String, usize)>>,
}

impl WriteLog {
    pub(crate) fn arm(&self, table: &str) {
        *self.armed.lock().expect("arm lock") = Some(table.to_string());
    }

    pub(crate) fn disarm(&self) {
        *self.armed.lock().expect("arm lock") = None;
    }

    pub(crate) fn faults(&self) -> usize {
        self.faults.load(Ordering::SeqCst)
    }

    pub(crate) fn attempts_on(&self, table: &str) -> usize {
        self.attempts.lock().expect("attempts lock").get(table).copied().unwrap_or(0)
    }

    /// Count one write attempt on `table` and refuse it when the table is armed.
    pub(crate) fn admit(&self, table: &str) -> StorageResult<()> {
        *self.attempts.lock().expect("attempts lock").entry(table.to_string()).or_insert(0) += 1;
        if self.armed.lock().expect("arm lock").as_deref() == Some(table) {
            self.faults.fetch_add(1, Ordering::SeqCst);
            return Err(StorageError::BackendError { underlying: format!("injected write fault on {table}") });
        }
        Ok(())
    }

    /// Arm read faults on `table`: each query of it is refused with a backend error until disarmed.
    pub(crate) fn arm_reads(&self, table: &str) {
        *self.read_armed.lock().expect("read arm lock") = Some(table.to_string());
    }

    pub(crate) fn disarm_reads(&self) {
        *self.read_armed.lock().expect("read arm lock") = None;
    }

    /// How many queries the armed read fault has refused: the spy that proves it fired.
    pub(crate) fn read_faults(&self) -> usize {
        self.read_faults.load(Ordering::SeqCst)
    }

    /// Refuse a query of an armed table, counting each refusal.
    pub(crate) fn admit_read(&self, table: &str) -> StorageResult<()> {
        if self.read_armed.lock().expect("read arm lock").as_deref() == Some(table) {
            self.read_faults.fetch_add(1, Ordering::SeqCst);
            return Err(StorageError::BackendError { underlying: format!("injected read fault on {table}") });
        }
        Ok(())
    }

    /// Record one admitted `delete_sync` on `table` with its predicate's bind count.
    pub(crate) fn record_delete(&self, table: &str, predicate: &StoragePredicate) {
        self.deletes.lock().expect("deletes lock").push((table.to_string(), predicate_bindings(predicate)));
    }

    /// The `delete_sync` calls recorded since the last take, in call order.
    pub(crate) fn take_deletes(&self) -> Vec<(String, usize)> {
        std::mem::take(&mut *self.deletes.lock().expect("deletes lock"))
    }
}

/// A forwarding `Storage` whose writes pass through `WriteLog::admit`. Everything else forwards
/// unchanged, as `CorpusInboundSyncStorage` forwards it.
pub(crate) struct FaultingWrites {
    pub(crate) base: Arc<dyn Storage>,
    pub(crate) log: Arc<WriteLog>,
}

impl Storage for FaultingWrites {
    fn configuration(&self) -> &EstateConfiguration {
        self.base.configuration()
    }

    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(FaultingRows { base: self.base.row_store(), log: Arc::clone(&self.log) })
    }

    fn blob_store(&self) -> Arc<dyn BlobStore> {
        self.base.blob_store()
    }

    fn audit_log(&self) -> Arc<dyn AuditLog> {
        self.base.audit_log()
    }

    fn observer(&self) -> Arc<dyn StorageObserver> {
        self.base.observer()
    }

    fn capture_inventory_snapshot(
        &self,
        limits: persistence_kit::InventorySnapshotLimits,
    ) -> persistence_kit::InventorySnapshotResult<persistence_kit::InventorySnapshot> {
        self.base.capture_inventory_snapshot(limits)
    }

    fn dataset_store(&self) -> StorageResult<Arc<dyn persistence_kit::dataset_store::DatasetStore>> {
        self.base.dataset_store()
    }

    fn merge_shard(&self, shard_path: &str, copy_sql: &[String]) -> StorageResult<()> {
        self.base.merge_shard(shard_path, copy_sql)
    }

    fn encryption_pending(&self) -> bool {
        self.base.encryption_pending()
    }

    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.base.open(schema)
    }

    fn close(&self) -> StorageResult<()> {
        self.base.close()
    }

    fn current_schema_version(&self) -> StorageResult<i32> {
        self.base.current_schema_version()
    }

    fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> {
        self.base.current_schema_version_for(kit_id)
    }

    fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<SchemaLedgerVersion> {
        self.base.schema_ledger_version_for(kit_id)
    }

    fn table_exists(&self, name: &str) -> StorageResult<bool> {
        self.base.table_exists(name)
    }

    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.base.open_existing(schema)
    }

    fn rename_schema_kit(&self, old_kit_id: &str, new_kit_id: &str) -> StorageResult<SchemaKitRenameOutcome> {
        self.base.rename_schema_kit(old_kit_id, new_kit_id)
    }

    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.base.migrate(schema)
    }

    fn transaction(
        &self,
        isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        let log = &self.log;
        self.base.transaction(isolation, &mut |transaction| block(&FaultingTxn { base: transaction, log: Arc::clone(log) }))
    }

    fn with_bulk_writes(&self, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.base.with_bulk_writes(block)
    }

    fn with_deferred_checkpoints(&self, wal_pages: i64, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.base.with_deferred_checkpoints(wal_pages, block)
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

/// The transaction a `FaultingWrites` block receives: its writes pass through the same log.
pub(crate) struct FaultingTxn<'a> {
    pub(crate) base: &'a dyn StorageTransaction,
    pub(crate) log: Arc<WriteLog>,
}

impl StorageTransaction for FaultingTxn<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(FaultingRows { base: self.base.row_store(), log: Arc::clone(&self.log) })
    }

    fn blob_store(&self) -> Arc<dyn BlobStore> {
        self.base.blob_store()
    }

    fn audit_log(&self) -> Arc<dyn AuditLog> {
        self.base.audit_log()
    }
}

/// The row store of `FaultingWrites`: every write passes `WriteLog::admit` before it reaches the
/// base store; reads forward unchanged.
pub(crate) struct FaultingRows {
    pub(crate) base: Arc<dyn RowStore>,
    pub(crate) log: Arc<WriteLog>,
}

impl RowStore for FaultingRows {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.log.admit(table)?;
        self.base.insert(table, values)
    }

    fn upsert(&self, table: &str, values: BTreeMap<String, TypedValue>, conflict: &[String]) -> StorageResult<RowHandle> {
        self.log.admit(table)?;
        self.base.upsert(table, values, conflict)
    }

    fn update(&self, table: &str, values: BTreeMap<String, TypedValue>, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.log.admit(table)?;
        self.base.update(table, values, predicate)
    }

    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.log.admit(table)?;
        self.base.delete(table, predicate)
    }

    fn insert_sync(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.log.admit(table)?;
        self.base.insert_sync(table, values)
    }

    fn upsert_sync(&self, table: &str, values: BTreeMap<String, TypedValue>, conflict: &[String]) -> StorageResult<RowHandle> {
        self.log.admit(table)?;
        self.base.upsert_sync(table, values, conflict)
    }

    fn delete_sync(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.log.admit(table)?;
        self.log.record_delete(table, predicate);
        self.base.delete_sync(table, predicate)
    }

    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.log.admit_read(table)?;
        self.base.query(table, predicate, order, limit, offset)
    }

    fn query_projected(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.log.admit_read(table)?;
        self.base.query_projected(table, columns, predicate, order, limit, offset)
    }

    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.base.count(table, predicate)
    }
}

/// A storage whose writes pass through `log`, so a test can fail one table's writes.
pub(crate) fn faulting(base: &Arc<dyn Storage>, log: &Arc<WriteLog>) -> Arc<dyn Storage> {
    Arc::new(FaultingWrites { base: Arc::clone(base), log: Arc::clone(log) })
}
