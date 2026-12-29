// Read-only registration fixtures: the declared-read check and the refusing storage the
// readonly_registration tests use.
// Past 150 lines: one test double implementing the Storage, StorageTransaction and RowStore traits; its impls work as one, so they stay in one file.
use super::*;

/// The table names registered on one `RefusingStorage` instance, shared with the row
/// stores it hands out.
pub(crate) type Declared = Arc<Mutex<BTreeSet<String>>>;

/// `Ok` when `table` was declared on the wrapper; otherwise the refusal PersistenceKit
/// push 2 will raise, carrying `UNDECLARED` and the table name.
pub(crate) fn check_declared(declared: &Declared, table: &str) -> StorageResult<()> {
    if declared.lock().expect("declared tables").contains(table) {
        return Ok(());
    }
    Err(StorageError::BackendError {
        underlying: format!("{UNDECLARED}: row access on undeclared table {table}"),
    })
}

/// A RowStore that forwards every call to a real one after checking that the table
/// was declared on the owning `RefusingStorage`.
pub(crate) struct RefusingRowStore {
    inner: Arc<dyn RowStore>,
    declared: Declared,
}

impl RowStore for RefusingRowStore {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        check_declared(&self.declared, table)?;
        self.inner.insert(table, values)
    }
    fn upsert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        check_declared(&self.declared, table)?;
        self.inner.upsert(table, values, conflict_columns)
    }
    fn update(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        predicate: &StoragePredicate,
    ) -> StorageResult<usize> {
        check_declared(&self.declared, table)?;
        self.inner.update(table, values, predicate)
    }
    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        check_declared(&self.declared, table)?;
        self.inner.delete(table, predicate)
    }
    fn insert_sync(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        check_declared(&self.declared, table)?;
        self.inner.insert_sync(table, values)
    }
    fn upsert_sync(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        check_declared(&self.declared, table)?;
        self.inner.upsert_sync(table, values, conflict_columns)
    }
    fn delete_sync(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        check_declared(&self.declared, table)?;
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
        check_declared(&self.declared, table)?;
        self.inner.query(table, predicate, order_by, limit, offset)
    }
    // Forwarded to the backend's own projected read (not the trait default), as the
    // production path reaches it.
    fn query_projected(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        check_declared(&self.declared, table)?;
        self.inner.query_projected(table, columns, predicate, order_by, limit, offset)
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
        check_declared(&self.declared, table)?;
        self.inner
            .query_projected_skip_corrupt(table, columns, predicate, order_by, limit, offset)
    }
    fn query_skip_corrupt(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        check_declared(&self.declared, table)?;
        self.inner.query_skip_corrupt(table, predicate, order_by, limit, offset)
    }
    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        check_declared(&self.declared, table)?;
        self.inner.count(table, predicate)
    }
}

/// A transaction whose row store refuses undeclared tables like the wrapper's own.
pub(crate) struct RefusingTransaction<'a> {
    inner: &'a dyn StorageTransaction,
    declared: Declared,
}

impl StorageTransaction for RefusingTransaction<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(RefusingRowStore { inner: self.inner.row_store(), declared: Arc::clone(&self.declared) })
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> {
        self.inner.blob_store()
    }
    fn audit_log(&self) -> Arc<dyn AuditLog> {
        self.inner.audit_log()
    }
}

/// Test-only Storage that forwards everything to an inner `SqliteStorage`, records the
/// tables of every declaration registered through its `open`, `migrate` or
/// `open_existing`, and refuses any row read, write, query or count on a table it has
/// not recorded. This is the rule PersistenceKit push 2 enforces in the backend.
/// `table_exists`, `open_existing` and `schema_ledger_version_for` are forwarded: their
/// trait defaults return `FeatureGated`.
pub(crate) struct RefusingStorage {
    inner: Arc<dyn Storage>,
    declared: Declared,
}

impl RefusingStorage {
    /// Wrap `inner`, with no table declared yet.
    pub(crate) fn wrap(inner: Arc<dyn Storage>) -> Arc<dyn Storage> {
        Arc::new(Self { inner, declared: Arc::new(Mutex::new(BTreeSet::new())) })
    }

    /// Record `schema`'s tables once its registration on the inner storage succeeded.
    fn record(&self, schema: &SchemaDeclaration, result: StorageResult<()>) -> StorageResult<()> {
        if result.is_ok() {
            let mut declared = self.declared.lock().expect("declared tables");
            declared.extend(schema.tables.iter().map(|table| table.name.clone()));
        }
        result
    }
}

impl Storage for RefusingStorage {
    fn configuration(&self) -> &EstateConfiguration {
        self.inner.configuration()
    }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(RefusingRowStore { inner: self.inner.row_store(), declared: Arc::clone(&self.declared) })
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> {
        self.inner.blob_store()
    }
    fn audit_log(&self) -> Arc<dyn AuditLog> {
        self.inner.audit_log()
    }
    fn observer(&self) -> Arc<dyn StorageObserver> {
        self.inner.observer()
    }
    fn encryption_pending(&self) -> bool {
        self.inner.encryption_pending()
    }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.record(schema, self.inner.open(schema))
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
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.record(schema, self.inner.open_existing(schema))
    }
    fn rename_schema_kit(&self, old_kit_id: &str, new_kit_id: &str) -> StorageResult<SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old_kit_id, new_kit_id)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.record(schema, self.inner.migrate(schema))
    }
    fn transaction(
        &self,
        isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        let declared = Arc::clone(&self.declared);
        self.inner.transaction(isolation, &mut |tx| {
            block(&RefusingTransaction { inner: tx, declared: Arc::clone(&declared) })
        })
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
}
