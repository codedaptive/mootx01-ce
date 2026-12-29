// One device in an erasure case: a standalone Corpus on its own estate, and the backend it runs on.
// Past 150 lines: the Device type and the methods the erasure test files call on it; one type and its methods stay in one file.
use super::*;

/// The storage backend a device's estate runs on.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Backend {
    /// A SQLite estate file in the device's scratch directory.
    Sqlite,
    /// An InMemory estate; the device has no scratch directory.
    InMemory,
}

/// One device: a standalone Corpus with the deterministic model on its own estate, SQLite
/// unless a test names the backend. The scratch directory is declared last so it is removed
/// after the storage is dropped.
pub(crate) struct Device {
    pub(crate) corpus: Corpus,
    pub(crate) storage: Arc<dyn Storage>,
    /// The SQLite estate's directory; `None` on the InMemory backend.
    pub(crate) scratch: Option<ScratchDir>,
}

impl Device {
    /// Open a fresh device on a SQLite estate. The Corpus open declares every standalone
    /// table, the erasure table included.
    pub(crate) fn open(tag: &str) -> Self {
        Self::open_on(tag, Backend::Sqlite)
    }

    /// Open a fresh device on `backend`, under a fresh estate id on either backend.
    pub(crate) fn open_on(tag: &str, backend: Backend) -> Self {
        let (storage, scratch): (Arc<dyn Storage>, _) = match backend {
            Backend::Sqlite => {
                let scratch = ScratchDir::new(tag);
                (open_estate(&scratch), Some(scratch))
            }
            Backend::InMemory => (
                Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory))),
                None,
            ),
        };
        let corpus = Corpus::open(Arc::clone(&storage), EmbeddingModelConfig::Deterministic).expect("open corpus");
        Device { corpus, storage, scratch }
    }

    /// The SQLite estate's scratch directory. Reopen and the raw-connection reads exist only
    /// for a SQLite device.
    pub(crate) fn sqlite_scratch(&self) -> &ScratchDir {
        self.scratch.as_ref().expect("a SQLite device")
    }

    /// Close the Corpus and its storage instance, and open both again over the same file.
    /// The open-time root recompute runs again. SQLite devices only.
    pub(crate) fn reopen(self) -> Self {
        let Device { corpus, storage, scratch } = self;
        let scratch = scratch.expect("reopen needs a SQLite device");
        drop(corpus);
        drop(storage);
        let storage = open_estate(&scratch);
        let corpus = Corpus::open(Arc::clone(&storage), EmbeddingModelConfig::Deterministic).expect("reopen corpus");
        Device { corpus, storage, scratch: Some(scratch) }
    }

    /// The inbound seam a sync engine is handed for this device.
    pub(crate) fn seam(&self) -> CorpusInboundSyncStorage {
        CorpusInboundSyncStorage::new(Arc::clone(&self.storage))
    }

    /// Deliver one row through the seam with `upsert_sync` on the `id` conflict column.
    pub(crate) fn deliver_upsert(&self, table: &str, values: BTreeMap<String, TypedValue>) {
        self.seam()
            .row_store()
            .upsert_sync(table, values, &["id".to_string()])
            .unwrap_or_else(|e| panic!("upsert_sync into {table} through the seam: {e}"));
    }

    /// Deliver one row through the seam with `insert_sync`. The write must return normally:
    /// a row under a held key is absorbed as a no-op, never refused (CORPUSKIT_SPEC § 13.4), so
    /// any error fails the test. A gate that expects a refusal calls `insert_sync` itself.
    pub(crate) fn deliver_insert(&self, table: &str, values: BTreeMap<String, TypedValue>) {
        self.seam()
            .row_store()
            .insert_sync(table, values)
            .unwrap_or_else(|e| panic!("insert_sync into {table} through the seam: {e}"));
    }

    /// Every chunk row of `source_id`, all columns, ordered by stamp.
    pub(crate) fn chunk_rows(&self, source_id: &str) -> Vec<BTreeMap<String, TypedValue>> {
        let predicate = StoragePredicate::Eq(Column::new("chunks", "source_id"), TypedValue::Text(source_id.into()));
        let mut rows: Vec<BTreeMap<String, TypedValue>> = self
            .storage
            .row_store()
            .query("chunks", Some(&predicate), &[], None, None)
            .expect("read chunk rows")
            .into_iter()
            .map(|row| row.values)
            .collect();
        rows.sort_by_key(row_stamp);
        rows
    }

    /// The chunk row with `id`, if held.
    pub(crate) fn chunk_row(&self, id: Uuid) -> Option<BTreeMap<String, TypedValue>> {
        let predicate = StoragePredicate::Eq(Column::new("chunks", "id"), TypedValue::Uuid(id));
        self.storage
            .row_store()
            .query("chunks", Some(&predicate), &[], None, None)
            .expect("read chunk row")
            .into_iter()
            .next()
            .map(|row| row.values)
    }

    /// Every `corpus_erasures` row the device holds.
    pub(crate) fn erasure_rows(&self) -> Vec<BTreeMap<String, TypedValue>> {
        self.storage
            .row_store()
            .query("corpus_erasures", None, &[], None, None)
            .expect("read corpus_erasures")
            .into_iter()
            .map(|row| row.values)
            .collect()
    }

    /// The `corpus_erasures` row of `source_id`, as the engine would ship it.
    pub(crate) fn erasure_row(&self, source_id: &str) -> BTreeMap<String, TypedValue> {
        let predicate =
            StoragePredicate::Eq(Column::new("corpus_erasures", "source_id"), TypedValue::Text(source_id.into()));
        self.storage
            .row_store()
            .query("corpus_erasures", Some(&predicate), &[], None, None)
            .expect("read corpus_erasures row")
            .into_iter()
            .max_by_key(|row| row_stamp(&row.values))
            .unwrap_or_else(|| panic!("no corpus_erasures row for {source_id}"))
            .values
    }

    /// The stored erasure stamp of `source_id`, through the public store read.
    pub(crate) fn erasure_stamp(&self, source_id: &str) -> Option<HLC> {
        CorpusErasureStore::new(Arc::clone(&self.storage))
            .erasure_stamp(source_id)
            .expect("read erasure stamp")
    }

    /// The raw `corpus_metadata.merkle_root` of `source_id`: `None` when no row is held.
    pub(crate) fn merkle_root(&self, source_id: &str) -> Option<TypedValue> {
        let predicate =
            StoragePredicate::Eq(Column::new("corpus_metadata", "source_id"), TypedValue::Text(source_id.into()));
        self.storage
            .row_store()
            .query("corpus_metadata", Some(&predicate), &[], None, None)
            .expect("read corpus_metadata")
            .into_iter()
            .next()
            .map(|row| row.values.get("merkle_root").cloned().unwrap_or(TypedValue::Null))
    }

    /// The raw `removed_sources.removed_at` of `source_id`.
    pub(crate) fn removed_at(&self, source_id: &str) -> Option<TypedValue> {
        let predicate =
            StoragePredicate::Eq(Column::new("removed_sources", "source_id"), TypedValue::Text(source_id.into()));
        self.storage
            .row_store()
            .query("removed_sources", Some(&predicate), &[], None, None)
            .expect("read removed_sources")
            .into_iter()
            .next()
            .and_then(|row| row.values.get("removed_at").cloned())
    }
}
