//! `FullFetchFaultStorage`, the storage decorator over `FullFetchFaultRowStore`, and
//! the store built on it.

use super::*;

/// A `Storage` decorator whose `row_store()` is a `FullFetchFaultRowStore`.
/// Every other operation forwards to the wrapped storage; transaction blocks
/// see the inner transaction unfaulted, since the build reads outside any
/// transaction.
pub(super) struct FullFetchFaultStorage {
    inner: Arc<dyn Storage>,
    rows: Arc<FullFetchFaultRowStore>,
}

impl FullFetchFaultStorage {
    /// Fault the next full fetch of `vectors`.
    pub(super) fn fault_next_full_fetch(&self, fault: FetchFault) {
        *self.rows.armed.lock().unwrap() = Some(fault);
    }
}

impl Storage for FullFetchFaultStorage {
    fn configuration(&self) -> &EstateConfiguration {
        self.inner.configuration()
    }

    fn row_store(&self) -> Arc<dyn RowStore> {
        self.rows.clone()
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
        self.inner.transaction(isolation, block)
    }
}

/// A store over a `FullFetchFaultStorage`, charging `ledger`, seeded with
/// `corpus()`.
pub(super) fn fault_store_on_ledger(
    ledger: &'static ResidentMemoryLedger,
) -> (VectorStore, Arc<FullFetchFaultStorage>) {
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    let inner: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(config));
    let rows = Arc::new(FullFetchFaultRowStore {
        inner: inner.row_store(),
        armed: Mutex::new(None),
    });
    let storage = Arc::new(FullFetchFaultStorage { inner, rows });
    let store = VectorStore::open(storage.clone() as Arc<dyn Storage>)
        .expect("VectorStore::open must succeed on InMemory")
        .with_resident_memory_ledger(ledger);
    add_floats(&store, &corpus(), MODEL);
    (store, storage)
}
