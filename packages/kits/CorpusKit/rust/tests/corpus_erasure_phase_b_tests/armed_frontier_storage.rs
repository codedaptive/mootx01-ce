// A device whose storage, once armed, records an erasure frontier at its next transaction boundary.
use super::*;

/// A forwarding `Storage` for the transaction gate. Once armed, its next `transaction` records
/// `frontier` for SOURCE_S on the unwrapped base, before the transaction opens, and then delegates
/// that transaction unchanged. Every other method forwards to the base.
pub(crate) struct ArmedFrontierStorage {
    pub(crate) base: Arc<dyn Storage>,
    pub(crate) frontier: HLC,
    pub(crate) armed: AtomicBool,
    pub(crate) fired: AtomicUsize,
}

impl ArmedFrontierStorage {
    pub(crate) fn arm(&self) {
        self.armed.store(true, Ordering::SeqCst);
    }

    /// How many times the frontier was recorded at a transaction boundary.
    pub(crate) fn fired(&self) -> usize {
        self.fired.load(Ordering::SeqCst)
    }
}

impl Storage for ArmedFrontierStorage {
    fn configuration(&self) -> &EstateConfiguration {
        self.base.configuration()
    }

    fn encryption_pending(&self) -> bool {
        self.base.encryption_pending()
    }

    fn row_store(&self) -> Arc<dyn RowStore> {
        self.base.row_store()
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

    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.base.open(schema)
    }

    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.base.open_existing(schema)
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

    fn table_exists(&self, name: &str) -> StorageResult<bool> {
        self.base.table_exists(name)
    }

    fn has_no_tables(&self) -> StorageResult<bool> {
        self.base.has_no_tables()
    }

    fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<SchemaLedgerVersion> {
        self.base.schema_ledger_version_for(kit_id)
    }

    fn rename_schema_kit(&self, old_kit_id: &str, new_kit_id: &str) -> StorageResult<SchemaKitRenameOutcome> {
        self.base.rename_schema_kit(old_kit_id, new_kit_id)
    }

    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.base.migrate(schema)
    }

    fn merge_shard(&self, shard_path: &str, copy_sql: &[String]) -> StorageResult<()> {
        self.base.merge_shard(shard_path, copy_sql)
    }

    fn transaction(
        &self,
        isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        if self.armed.swap(false, Ordering::SeqCst) {
            self.fired.fetch_add(1, Ordering::SeqCst);
            CorpusErasureStore::new(Arc::clone(&self.base))
                .record_erasure(SOURCE_S, self.frontier)
                .expect("record the frontier before the canonical transaction opens");
        }
        self.base.transaction(isolation, block)
    }
}

/// A standalone corpus over a SQLite estate, reached through `ArmedFrontierStorage`. The scratch
/// directory is declared last, so it is removed after the corpus and storage are dropped.
pub(crate) struct ArmedDevice {
    pub(crate) corpus: Corpus,
    pub(crate) storage: Arc<dyn Storage>,
    pub(crate) decorator: Arc<ArmedFrontierStorage>,
    pub(crate) _scratch: ScratchDir,
}

/// The real random-indexing provider from the dev-only providers crate. It is count-capable:
/// new eligible inserts contribute to its maintained counts and the corpus's vocabulary anchor.
pub(crate) fn ri_model() -> EmbeddingModelConfig {
    EmbeddingModelConfig::RandomIndexing { provider: Box::new(RandomIndexingProvider::new()) }
}

pub(crate) fn armed_device(tag: &str, frontier: HLC) -> ArmedDevice {
    let scratch = ScratchDir::new(tag);
    let decorator = Arc::new(ArmedFrontierStorage {
        base: open_estate(&scratch),
        frontier,
        armed: AtomicBool::new(false),
        fired: AtomicUsize::new(0),
    });
    let storage: Arc<dyn Storage> = decorator.clone();
    let corpus = Corpus::open(Arc::clone(&storage), ri_model()).expect("open corpus over the armed storage");
    ArmedDevice { corpus, storage, decorator, _scratch: scratch }
}
