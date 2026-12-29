// One device: a standalone Corpus on its own SQLite estate, with the helpers the cases drive it through.
use super::*;

/// One device: a standalone Corpus on its own SQLite estate. The scratch directory is declared
/// last, so it is removed after the corpus and storage are dropped.
pub(crate) struct Device {
    pub(crate) corpus: Corpus,
    pub(crate) storage: Arc<dyn Storage>,
    pub(crate) scratch: ScratchDir,
}

impl Device {
    /// A device with the deterministic model: lexical and vector lanes, no float lane.
    pub(crate) fn open(tag: &str) -> Self {
        Self::with_model(tag, EmbeddingModelConfig::Deterministic)
    }

    /// A device whose host provider carries the float lane, so both sources are float hits.
    pub(crate) fn open_float(tag: &str) -> Self {
        Self::with_model(tag, EmbeddingModelConfig::Pretrained { provider: Box::new(WordVectorProvider) })
    }

    pub(crate) fn with_model(tag: &str, model: EmbeddingModelConfig) -> Self {
        let scratch = ScratchDir::new(tag);
        let storage = open_estate(&scratch);
        let corpus = Corpus::open(Arc::clone(&storage), model).expect("open corpus");
        Device { corpus, storage, scratch }
    }

    /// Close the corpus and storage and open both again over the same file. Deterministic
    /// devices only.
    pub(crate) fn reopen(self) -> Self {
        let Device { corpus, storage, scratch } = self;
        drop(corpus);
        drop(storage);
        let storage = open_estate(&scratch);
        let corpus = Corpus::open(Arc::clone(&storage), EmbeddingModelConfig::Deterministic).expect("reopen corpus");
        Device { corpus, storage, scratch }
    }

    /// Deliver one row through the inbound seam with `upsert_sync` on `id`. The seam's `StorageError`
    /// comes back unchanged.
    pub(crate) fn deliver(&self, table: &str, values: Row) -> StorageResult<()> {
        let seam = CorpusInboundSyncStorage::new(Arc::clone(&self.storage));
        seam.row_store()
            .upsert_sync(table, values, &["id".to_string()])
            .map(|_| ())
    }

    /// Deliver every erasure row of `rows` through the seam.
    pub(crate) fn deliver_erasures(&self, rows: Vec<Row>) {
        for row in rows {
            self.deliver("corpus_erasures", row).expect("deliver the erasure through the seam");
        }
    }

    /// Every chunk row of `source_id`.
    pub(crate) fn chunk_rows(&self, source_id: &str) -> Vec<Row> {
        let predicate = StoragePredicate::Eq(Column::new("chunks", "source_id"), TypedValue::Text(source_id.into()));
        self.storage
            .row_store()
            .query("chunks", Some(&predicate), &[], None, None)
            .expect("read chunk rows")
            .into_iter()
            .map(|row| row.values)
            .collect()
    }

    /// The chunk rows of `source_id` that still hold text (a scrubbed row holds "").
    pub(crate) fn texted_rows(&self, source_id: &str) -> Vec<Row> {
        self.chunk_rows(source_id).into_iter().filter(|row| !row_text(row).is_empty()).collect()
    }

    pub(crate) fn chunk_ids(&self, source_id: &str) -> Vec<Uuid> {
        self.chunk_rows(source_id).iter().map(row_id).collect()
    }

    /// Every `corpus_erasures` row of `source_id`, as the engine would ship it.
    pub(crate) fn erasure_rows(&self, source_id: &str) -> Vec<Row> {
        let predicate =
            StoragePredicate::Eq(Column::new("corpus_erasures", "source_id"), TypedValue::Text(source_id.into()));
        self.storage
            .row_store()
            .query("corpus_erasures", Some(&predicate), &[], None, None)
            .expect("read corpus_erasures")
            .into_iter()
            .map(|row| row.values)
            .collect()
    }

    /// The folded erasure stamp of `source_id` through the public store read.
    pub(crate) fn erasure_stamp(&self, source_id: &str) -> Option<HLC> {
        CorpusErasureStore::new(Arc::clone(&self.storage))
            .erasure_stamp(source_id)
            .expect("read the erasure stamp")
    }
}
