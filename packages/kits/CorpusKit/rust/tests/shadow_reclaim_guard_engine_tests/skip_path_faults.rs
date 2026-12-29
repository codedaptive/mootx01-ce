// Skip-path faults: the faulting row store, storage and content source the skip_path_abandon tests use.
// Past 150 lines: one test double implementing the Storage and RowStore traits with its content source; its impls work as one, so they stay in one file.
use super::*;

/// The text the injected storage fault carries. T5 looks for it in the error the
/// reindex returns, so it proves the returned error is the abandon's own.
pub(crate) const SKIP_ABANDON_FAULT: &str = "INJECTED_SKIP_ABANDON_FAULT";

/// The table the shadow registry lives in. `abandon_shadow_generation` opens with a
/// `query` of it, so a fault on this table is the first thing an abandon meets.
pub(crate) const REGISTRY_TABLE: &str = "vector_generations";

/// A RowStore that forwards to a real one and, while `armed` is set, fails every
/// operation on `vector_generations` with a `StorageError`. Every other table is
/// untouched, so a pass that is already running keeps working until it reaches the
/// registry. `abandon_shadow_generation` reaches rows through `Storage::row_store()`
/// and never through a transaction, so wrapping the row store covers its path.
pub(crate) struct FaultingRowStore {
    inner: Arc<dyn RowStore>,
    armed: Arc<AtomicBool>,
}

impl FaultingRowStore {
    /// `Err` when the fault is armed and `table` is the registry.
    fn check(&self, table: &str) -> StorageResult<()> {
        if table == REGISTRY_TABLE && self.armed.load(Ordering::SeqCst) {
            return Err(StorageError::BackendUnavailable { reason: SKIP_ABANDON_FAULT.into() });
        }
        Ok(())
    }
}

impl RowStore for FaultingRowStore {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.check(table)?;
        self.inner.insert(table, values)
    }
    fn upsert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        self.check(table)?;
        self.inner.upsert(table, values, conflict_columns)
    }
    fn update(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        predicate: &StoragePredicate,
    ) -> StorageResult<usize> {
        self.check(table)?;
        self.inner.update(table, values, predicate)
    }
    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.check(table)?;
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
        self.check(table)?;
        self.inner.query(table, predicate, order_by, limit, offset)
    }
    // Forwarded to the backend's own override, as the production path does; the
    // fault check runs first so the projected read fails like the plain one.
    fn query_projected(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.check(table)?;
        self.inner.query_projected(table, columns, predicate, order_by, limit, offset)
    }
    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.check(table)?;
        self.inner.count(table, predicate)
    }
}

/// A Storage that forwards to a real one and hands out `FaultingRowStore`s. Both
/// the engine and the VectorStore it builds read rows through `row_store()`, so the
/// one `armed` flag governs every registry read the pass makes.
pub(crate) struct FaultingStorage {
    pub(crate) inner: Arc<dyn Storage>,
    pub(crate) armed: Arc<AtomicBool>,
}

impl Storage for FaultingStorage {
    fn configuration(&self) -> &EstateConfiguration {
        self.inner.configuration()
    }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(FaultingRowStore {
            inner: self.inner.row_store(),
            armed: Arc::clone(&self.armed),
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
        self.inner.transaction(isolation, block)
    }
}

/// T5's canonical source. It wraps the shared fixture source and, on its first
/// `record()` call, does two things: it arms the registry fault, and it cancels the
/// budget the pass runs under. The first `record()` happens while training reads the
/// corpus, after the pass began its shadow. The budget check that follows reports
/// `Cancelled`, the span takes its skip path, and that path's abandon is the first
/// registry operation after the arm, so it is the call that fails.
pub(crate) struct SkipPathFaultSource {
    pub(crate) inner: Arc<Source>,
    pub(crate) armed: Arc<AtomicBool>,
    pub(crate) budget: RetrainingBudget,
    /// Set once the first `record()` call armed the fault and cancelled the budget.
    pub(crate) fired: AtomicBool,
}

impl CorpusContentSource for SkipPathFaultSource {
    fn record(&self, id: &str) -> Result<Option<CorpusContentRecord>, CorpusKitError> {
        if !self.fired.swap(true, Ordering::SeqCst) {
            self.armed.store(true, Ordering::SeqCst);
            // RetrainingBudget shares its cancel flag across clones, so cancelling
            // this clone cancels the budget the pass is running under.
            self.budget.cancel();
        }
        self.inner.record(id)
    }

    fn changes(
        &self,
        cursor: Option<&str>,
        limit: usize,
    ) -> Result<CorpusContentChangeBatch, CorpusKitError> {
        self.inner.changes(cursor, limit)
    }

    fn active_content_ids(&self) -> Result<Vec<CorpusContentId>, CorpusKitError> {
        self.inner.active_content_ids()
    }
}
