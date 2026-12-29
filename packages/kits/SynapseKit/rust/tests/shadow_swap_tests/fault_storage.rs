//! `FaultStorage`: a SQLite storage that vends `FaultRowStore`s, and its transaction.

use super::*;

/// FaultStorage: wraps `SqliteStorage` and vends a `FaultRowStore` from
/// `row_store()`. All other `Storage` methods delegate to the inner store.
pub(super) struct FaultStorage {
    pub(super) inner: Arc<SqliteStorage>,
    /// Pre-constructed fault row store — the same instance is returned on
    /// every `row_store()` call so atomic counters track across multiple calls.
    pub(super) fault_row_store: Arc<FaultRowStore>,
}

impl FaultStorage {
    pub(super) fn new(inner: Arc<SqliteStorage>, armed: Arc<AtomicBool>) -> Self {
        let inner_row_store = Storage::row_store(&*inner);
        let fault_row_store = Arc::new(FaultRowStore {
            inner: inner_row_store,
            armed,
            vgen_upsert_count: Arc::new(AtomicU64::new(0)),
            hooks: Arc::new(FaultHooks::default()),
        });
        FaultStorage { inner, fault_row_store }
    }
}

impl Storage for FaultStorage {
    fn configuration(&self) -> &EstateConfiguration {
        // Borrow chains through Arc: lifetime of returned ref is bounded by &self.
        self.inner.configuration()
    }

    fn row_store(&self) -> Arc<dyn RowStore> {
        // Return the same shared FaultRowStore on every call — the atomic counter
        // tracks upserts across all calls VectorStore makes during publish.
        self.fault_row_store.clone()
    }

    fn blob_store(&self) -> Arc<dyn BlobStore> {
        Storage::blob_store(&*self.inner)
    }

    fn audit_log(&self) -> Arc<dyn AuditLog> {
        Storage::audit_log(&*self.inner)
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
        // The block's row store is the same fault over the transaction's own:
        // VectorStore's flip writes through the block's handle
        // (PERSISTENCEKIT_SPEC B-2a).
        let armed = self.fault_row_store.armed.clone();
        let count = self.fault_row_store.vgen_upsert_count.clone();
        let hooks = self.fault_row_store.hooks.clone();
        self.inner.transaction(isolation, &mut |txn| {
            block(&FaultTransaction {
                base: txn,
                rows: Arc::new(FaultRowStore {
                    inner: txn.row_store(),
                    armed: armed.clone(),
                    vgen_upsert_count: count.clone(),
                    hooks: hooks.clone(),
                }),
            })
        })
    }
}

/// The transaction a `FaultStorage` block receives.
pub(super) struct FaultTransaction<'a> {
    pub(super) base: &'a dyn StorageTransaction,
    pub(super) rows: Arc<FaultRowStore>,
}

impl StorageTransaction for FaultTransaction<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> {
        self.rows.clone()
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> {
        self.base.blob_store()
    }
    fn audit_log(&self) -> Arc<dyn AuditLog> {
        self.base.audit_log()
    }
}

// ── Registry reads that overlap a flip or a reclaim ───────────────────────────

/// A real-SQLite `FaultStorage` with the schema applied, unarmed.
pub(super) fn open_fault_storage(db: &str) -> (Arc<FaultStorage>, Arc<AtomicBool>) {
    let sqlite = Arc::new(SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: db.to_string(), busy_timeout_secs: 5.0 },
    )).expect("open SqliteStorage for FaultStorage"));
    let armed = Arc::new(AtomicBool::new(false));
    let storage = Arc::new(FaultStorage::new(sqlite, armed.clone()));
    storage.open(&VectorStore::schema_declaration()).expect("open schema");
    (storage, armed)
}
