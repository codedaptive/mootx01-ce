// Storage wrapper for the basis-owed tests that counts the reads each check makes.
// Past 150 lines: one test double implementing the Storage and RowStore traits; its impls work as one, so they stay in one file.
use super::*;

// ── Counting storage ────────────────────────────────────────────────────────

#[derive(Default)]
pub(crate) struct ReadCounters {
    pub(crate) basis_reads: AtomicUsize,
    pub(crate) basis_meta_reads: AtomicUsize,
    pub(crate) basis_payload_rows: AtomicUsize,
    pub(crate) index_state_rows: AtomicUsize,
}

impl ReadCounters {
    pub(crate) fn reset(&self) {
        self.basis_reads.store(0, Ordering::SeqCst);
        self.basis_meta_reads.store(0, Ordering::SeqCst);
        self.basis_payload_rows.store(0, Ordering::SeqCst);
        self.index_state_rows.store(0, Ordering::SeqCst);
    }
    pub(crate) fn observe(&self, table: &str, rows: &[StorageRow]) {
        match table {
            "corpus_provider_basis_meta" => {
                self.basis_meta_reads.fetch_add(1, Ordering::SeqCst);
            }
            "corpus_provider_basis" => {
                self.basis_reads.fetch_add(1, Ordering::SeqCst);
                let n = rows.iter().filter(|r| r.get("basis").is_some()).count();
                self.basis_payload_rows.fetch_add(n, Ordering::SeqCst);
            }
            "corpus_index_state" => {
                self.index_state_rows.fetch_add(rows.len(), Ordering::SeqCst);
            }
            _ => {}
        }
    }
}

pub(crate) struct CountingRowStore {
    pub(crate) inner: Arc<dyn RowStore>,
    pub(crate) counters: Arc<ReadCounters>,
}

impl RowStore for CountingRowStore {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.inner.insert(table, values)
    }
    fn upsert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        self.inner.upsert(table, values, conflict_columns)
    }
    fn update(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        predicate: &StoragePredicate,
    ) -> StorageResult<usize> {
        self.inner.update(table, values, predicate)
    }
    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.inner.delete(table, predicate)
    }
    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        let rows = self.inner.query(table, predicate, order_by, limit, offset)?;
        self.counters.observe(table, &rows);
        Ok(rows)
    }
    // Forwarded to the backend's own override so the column projection is
    // pushed into SQL exactly as in production.
    fn query_projected(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        let rows = self
            .inner
            .query_projected(table, columns, predicate, order_by, limit, offset)?;
        self.counters.observe(table, &rows);
        Ok(rows)
    }
    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        let count = self.inner.count(table, predicate)?;
        self.counters.observe(table, &[]);
        Ok(count)
    }
}

pub(crate) struct CountingStorage {
    pub(crate) inner: Arc<dyn Storage>,
    pub(crate) counters: Arc<ReadCounters>,
}

impl Storage for CountingStorage {
    fn configuration(&self) -> &EstateConfiguration {
        self.inner.configuration()
    }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(CountingRowStore {
            inner: self.inner.row_store(),
            counters: Arc::clone(&self.counters),
        })
    }
    fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> {
        self.inner.blob_store()
    }
    fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> {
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
        self.inner.transaction(isolation, &mut |tx| {
            block(&CountingTransaction { inner: tx, counters: Arc::clone(&self.counters) })
        })
    }
}

pub(crate) fn make_scratch_storage() -> (Arc<dyn Storage>, Arc<ReadCounters>, TempDir) {
    let dir = std::env::temp_dir().join(format!("basis-owed-rs-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    let path = dir.join("owed.sqlite3").to_string_lossy().into_owned();
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
    );
    let real: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).expect("open SQLite"));
    let counters = Arc::new(ReadCounters::default());
    let storage: Arc<dyn Storage> =
        Arc::new(CountingStorage { inner: real, counters: Arc::clone(&counters) });
    (storage, counters, TempDir(dir))
}
