// codechi:test rit
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, atomic::{AtomicBool, AtomicUsize, Ordering}};

use corpus_kit::{CorpusContentConfiguration, CorpusContentEngine, CorpusContentStore, CorpusDocumentStore,
    CorpusIndexUnitPolicy, CorpusOperatingMode, EmbeddingModelConfig};
use corpus_kit_providers::RandomIndexingProvider;
use persistence_kit::{AuditLog, BlobStore, EstateConfiguration, IsolationLevel, OrderClause,
    RowHandle, RowStore, SchemaDeclaration, SchemaKitRenameOutcome, Storage, StorageError,
    StorageObserver, StoragePredicate, StorageResult, StorageRow, StorageTransaction, TypedValue};
use persistence_kit::inmemory::InMemoryStorage;
use uuid::Uuid;

pub(crate) struct Probe {
    pub outer: AtomicUsize,
    pub transactions: AtomicUsize,
    pub armed: AtomicBool,
    pub hits: AtomicUsize,
    pub fault_table: &'static str,
    pub chunk_ids: Mutex<Vec<Uuid>>,
}

impl Probe {
    pub fn new(fault_table: &'static str) -> Self {
        Self { outer: AtomicUsize::new(0), transactions: AtomicUsize::new(0),
            armed: AtomicBool::new(false), hits: AtomicUsize::new(0), fault_table,
            chunk_ids: Mutex::new(Vec::new()) }
    }
}

struct ProbeRows {
    inner: Arc<dyn RowStore>,
    probe: Arc<Probe>,
    in_transaction: bool,
    wrote_iix: Arc<AtomicBool>,
}

impl ProbeRows {
    fn write(&self, table: &str) -> StorageResult<()> {
        if table.starts_with("iix_") {
            if self.in_transaction { self.wrote_iix.store(true, Ordering::SeqCst); }
            else { self.probe.outer.fetch_add(1, Ordering::SeqCst); }
        }
        if self.in_transaction && table == self.probe.fault_table && self.probe.armed.load(Ordering::SeqCst) {
            if self.probe.hits.fetch_add(1, Ordering::SeqCst) == 1 {
                return Err(StorageError::BackendUnavailable { reason: "injected write failure".into() });
            }
        }
        Ok(())
    }
}

impl RowStore for ProbeRows {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        if table == "chunks" && self.in_transaction && self.probe.armed.load(Ordering::SeqCst) {
            if let Some(TypedValue::Uuid(id)) = values.get("id") {
                self.probe.chunk_ids.lock().unwrap().push(*id);
            }
        }
        self.write(table)?; self.inner.insert(table, values)
    }
    fn upsert(&self, table: &str, values: BTreeMap<String, TypedValue>, columns: &[String]) -> StorageResult<RowHandle> {
        self.write(table)?; self.inner.upsert(table, values, columns)
    }
    fn update(&self, table: &str, values: BTreeMap<String, TypedValue>, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.inner.update(table, values, predicate)
    }
    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.inner.delete(table, predicate)
    }
    fn query(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        self.inner.query(table, predicate, order, limit, offset)
    }
    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.inner.count(table, predicate)
    }
}

struct ProbeTransaction<'a> {
    inner: &'a dyn StorageTransaction,
    probe: Arc<Probe>,
    wrote_iix: Arc<AtomicBool>,
}
impl StorageTransaction for ProbeTransaction<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(ProbeRows { inner: self.inner.row_store(), probe: self.probe.clone(),
            in_transaction: true, wrote_iix: self.wrote_iix.clone() })
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.inner.audit_log() }
}

pub(crate) struct ProbeStorage {
    pub inner: Arc<dyn Storage>,
    pub probe: Arc<Probe>,
}
impl Storage for ProbeStorage {
    fn configuration(&self) -> &EstateConfiguration { self.inner.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(ProbeRows { inner: self.inner.row_store(), probe: self.probe.clone(),
            in_transaction: false, wrote_iix: Arc::new(AtomicBool::new(false)) })
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.inner.audit_log() }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.inner.observer() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open(schema) }
    fn close(&self) -> StorageResult<()> { self.inner.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
    fn current_schema_version_for(&self, kit: &str) -> StorageResult<i32> { self.inner.current_schema_version_for(kit) }
    fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<SchemaKitRenameOutcome> { self.inner.rename_schema_kit(old, new) }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.migrate(schema) }
    fn transaction(&self, isolation: IsolationLevel, block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
        let wrote = Arc::new(AtomicBool::new(false));
        let result = self.inner.transaction(isolation, &mut |txn| {
            block(&ProbeTransaction { inner: txn, probe: self.probe.clone(), wrote_iix: wrote.clone() })
        });
        if result.is_ok() && wrote.load(Ordering::SeqCst) { self.probe.transactions.fetch_add(1, Ordering::SeqCst); }
        result
    }
}

/// SPEC I-23; Swift ReindexBatchTransactionTests.bm25RowsAreBracketed.
#[test]
fn bm25_rows_are_bracketed() {
    let _guard = crate::serial::shared_lock();
    let base: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), persistence_kit::BackendConfiguration::InMemory)));
    let probe = Arc::new(Probe::new(""));
    let storage: Arc<dyn Storage> = Arc::new(ProbeStorage { inner: base, probe: probe.clone() });
    let source = Arc::new(CorpusDocumentStore::new(storage.clone()));
    let config = CorpusContentConfiguration::new(CorpusOperatingMode::Standalone, CorpusIndexUnitPolicy::WholeContent).unwrap();
    let engine = CorpusContentEngine::open(storage.clone(), config, source.clone(), vec![EmbeddingModelConfig::RandomIndexing { provider: Box::new(RandomIndexingProvider::new()) }]).unwrap();
    for i in 0..6 { source.put(&format!("alpha record{i}"), &format!("doc-{i}"), 1_000_000).unwrap(); }
    engine.reindex(1_700_000_000_000).unwrap();
    assert_eq!(probe.outer.load(Ordering::SeqCst), 0);
    assert_eq!(probe.transactions.load(Ordering::SeqCst), 1);
    assert_eq!(storage.row_store().count("iix_doclens", None).unwrap(), 6);
    assert!(storage.row_store().count("iix_termfreqs", None).unwrap() > 6);
}
