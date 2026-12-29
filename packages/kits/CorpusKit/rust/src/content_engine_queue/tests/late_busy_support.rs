// late_busy_support.rs: `late_busy_fixture` and its late-busy storage fake, shared fixtures for the late-write busy seam; over 150 lines because splitting the storage trait impls would split one fake.
use super::super::*;
use super::support::*;
use crate::{
    content::CorpusContentStore, CorpusContentChange, CorpusContentConfiguration,
    CorpusDocumentStore, CorpusIndexUnitPolicy, CorpusOperatingMode, EmbeddingModelConfig,
};
use persistence_kit::Storage;

/// Selects a late transaction by its written table.
#[derive(Default)]
pub(super) struct LateBusyControl {
    pub(super) target: Mutex<Option<&'static str>>,
    pub(super) failures: std::sync::atomic::AtomicUsize,
}

/// Records written tables while preserving the real transaction's reads and writes.
struct LateWriteRows {
    inner: Arc<dyn persistence_kit::RowStore>,
    tables: Arc<Mutex<HashSet<String>>>,
}

impl persistence_kit::RowStore for LateWriteRows {
    /// Forward insertion to the transaction's row store.
    fn insert(&self, table: &str, values: std::collections::BTreeMap<String, persistence_kit::TypedValue>) -> persistence_kit::StorageResult<persistence_kit::RowHandle> {
        self.tables.lock().expect("written tables").insert(table.to_string());
        self.inner.insert(table, values)
    }
    /// Record which late write this transaction contains, then forward the upsert.
    fn upsert(&self, table: &str, values: std::collections::BTreeMap<String, persistence_kit::TypedValue>, columns: &[String]) -> persistence_kit::StorageResult<persistence_kit::RowHandle> {
        self.tables.lock().expect("written tables").insert(table.to_string());
        self.inner.upsert(table, values, columns)
    }
    /// Forward updates to the transaction's row store.
    fn update(&self, table: &str, values: std::collections::BTreeMap<String, persistence_kit::TypedValue>, predicate: &persistence_kit::StoragePredicate) -> persistence_kit::StorageResult<usize> {
        self.inner.update(table, values, predicate)
    }
    /// Forward deletes to the transaction's row store.
    fn delete(&self, table: &str, predicate: &persistence_kit::StoragePredicate) -> persistence_kit::StorageResult<usize> {
        self.inner.delete(table, predicate)
    }
    /// Forward queries to the transaction's row store.
    fn query(&self, table: &str, predicate: Option<&persistence_kit::StoragePredicate>, order: &[persistence_kit::OrderClause], limit: Option<usize>, offset: Option<usize>) -> persistence_kit::StorageResult<Vec<persistence_kit::StorageRow>> {
        self.inner.query(table, predicate, order, limit, offset)
    }
    /// Forward counts to the transaction's row store.
    fn count(&self, table: &str, predicate: Option<&persistence_kit::StoragePredicate>) -> persistence_kit::StorageResult<usize> {
        self.inner.count(table, predicate)
    }
}

/// Supplies a table-recording row store inside the backend's rollback boundary.
struct LateWriteTransaction<'a> {
    inner: &'a dyn persistence_kit::StorageTransaction,
    tables: Arc<Mutex<HashSet<String>>>,
}

impl persistence_kit::StorageTransaction for LateWriteTransaction<'_> {
    /// Wrap transaction rows so the late-write table is observable.
    fn row_store(&self) -> Arc<dyn persistence_kit::RowStore> {
        Arc::new(LateWriteRows { inner: self.inner.row_store(), tables: Arc::clone(&self.tables) })
    }
    /// Preserve the transaction's blob store.
    fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> { self.inner.blob_store() }
    /// Preserve the transaction's audit log.
    fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> { self.inner.audit_log() }
}

struct LateBusyStorage {
    inner: Arc<dyn Storage>,
    control: Arc<LateBusyControl>,
}

impl Storage for LateBusyStorage {
    /// Forward this storage operation to the in-memory backend.
    fn configuration(&self) -> &persistence_kit::EstateConfiguration {
        self.inner.configuration()
    }
    /// Forward this storage operation to the in-memory backend.
    fn row_store(&self) -> Arc<dyn persistence_kit::RowStore> {
        self.inner.row_store()
    }
    /// Forward this storage operation to the in-memory backend.
    fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> {
        self.inner.blob_store()
    }
    /// Forward this storage operation to the in-memory backend.
    fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> {
        self.inner.audit_log()
    }
    /// Forward this storage operation to the in-memory backend.
    fn observer(&self) -> Arc<dyn persistence_kit::StorageObserver> {
        self.inner.observer()
    }
    /// Forward this storage operation to the in-memory backend.
    fn dataset_store(
        &self,
    ) -> persistence_kit::StorageResult<Arc<dyn persistence_kit::dataset_store::DatasetStore>>
    {
        self.inner.dataset_store()
    }
    /// Forward this storage operation to the in-memory backend.
    fn merge_shard(
        &self,
        shard_path: &str,
        copy_sql: &[String],
    ) -> persistence_kit::StorageResult<()> {
        self.inner.merge_shard(shard_path, copy_sql)
    }
    /// Forward this storage operation to the in-memory backend.
    fn encryption_pending(&self) -> bool {
        self.inner.encryption_pending()
    }
    /// Forward this storage operation to the in-memory backend.
    fn open(&self, schema: &persistence_kit::SchemaDeclaration) -> persistence_kit::StorageResult<()> {
        self.inner.open(schema)
    }
    /// Forward this storage operation to the in-memory backend.
    fn close(&self) -> persistence_kit::StorageResult<()> {
        self.inner.close()
    }
    /// Forward this storage operation to the in-memory backend.
    fn current_schema_version(&self) -> persistence_kit::StorageResult<i32> {
        self.inner.current_schema_version()
    }
    /// Forward this storage operation to the in-memory backend.
    fn current_schema_version_for(&self, kit_id: &str) -> persistence_kit::StorageResult<i32> {
        self.inner.current_schema_version_for(kit_id)
    }
    /// Forward this storage operation to the in-memory backend.
    fn rename_schema_kit(
        &self,
        old_kit_id: &str,
        new_kit_id: &str,
    ) -> persistence_kit::StorageResult<persistence_kit::SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old_kit_id, new_kit_id)
    }
    fn open_existing(&self, schema: &persistence_kit::SchemaDeclaration) -> persistence_kit::StorageResult<()> {
        self.inner.open_existing(schema)
    }
    fn migrate(&self, schema: &persistence_kit::SchemaDeclaration) -> persistence_kit::StorageResult<()> {
        self.inner.migrate(schema)
    }
    /// Roll back a transaction that writes the armed late-write table.
    fn transaction(
        &self,
        isolation: persistence_kit::IsolationLevel,
        block: &mut dyn FnMut(&dyn persistence_kit::StorageTransaction) -> persistence_kit::StorageResult<()>,
    ) -> persistence_kit::StorageResult<()> {
        self.inner.transaction(isolation, &mut |transaction| {
            let tables = Arc::new(Mutex::new(HashSet::new()));
            block(&LateWriteTransaction { inner: transaction, tables: Arc::clone(&tables) })?;
            let target = *self.control.target.lock().expect("target table");
            if target.is_some_and(|table| tables.lock().expect("written tables").contains(table)) {
                self.control.failures.fetch_add(1, Ordering::SeqCst);
                return Err(persistence_kit::StorageError::BackendError {
                    underlying: "database is locked".into(),
                });
            }
            Ok(())
        })
    }
    /// Forward this storage operation to the in-memory backend.
    fn with_bulk_writes(
        &self,
        block: &mut dyn FnMut() -> persistence_kit::StorageResult<()>,
    ) -> persistence_kit::StorageResult<()> {
        self.inner.with_bulk_writes(block)
    }
    /// Forward this storage operation to the in-memory backend.
    fn with_deferred_checkpoints(
        &self,
        wal_pages: i64,
        block: &mut dyn FnMut() -> persistence_kit::StorageResult<()>,
    ) -> persistence_kit::StorageResult<()> {
        self.inner.with_deferred_checkpoints(wal_pages, block)
    }
}

/// Build a single-record fixture whose late-write transaction can be rolled back busy.
/// The source and queue are created before the fault is armed.
pub(super) fn late_busy_fixture(id: &str, text: &str) -> (BusyFixture, Arc<LateBusyControl>) {
    let base: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    crate::schema_profile::test_profile_store::migrate_standalone_profile(base.as_ref(), false);
    let control = Arc::new(LateBusyControl::default());
    let storage: Arc<dyn Storage> = Arc::new(LateBusyStorage {
        inner: base,
        control: Arc::clone(&control),
    });
    let source = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    let record = source.put(text, id, 10).expect("put source");
    let engine = Arc::new(
        CorpusContentEngine::open(
            Arc::clone(&storage),
            CorpusContentConfiguration::new(
                CorpusOperatingMode::Standalone,
                CorpusIndexUnitPolicy::WholeContent,
            )
            .expect("configuration"),
            Arc::clone(&source) as Arc<dyn crate::CorpusContentSource>,
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("engine"),
    );
    let queue_storage: Arc<dyn Storage> =
        Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    PersistenceKitBackend::open_schema(queue_storage.as_ref()).expect("queue schema");
    let backend: Box<dyn QueueBackend> =
        Box::new(PersistenceKitBackend::new(Arc::clone(&queue_storage)));
    let queue = QueueKit::new(backend);
    let fixture = BusyFixture {
        engine,
        source,
        queue,
        queue_storage,
        record_id: record.id.clone(),
        job_id: JobId(format!("job-{id}")),
    };
    fixture.enqueue(
        &fixture.job_id.0.clone(),
        ContentIndexJob::from_change(
            &CorpusContentChange::Upsert {
                id: record.id,
                revision: record.revision,
                digest: record.digest,
            },
            None,
        ),
        10,
    );
    (fixture, control)
}
