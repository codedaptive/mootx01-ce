// A Corpus shared with the import paths, on a SQLite or an InMemory estate.
use super::*;

// ── S249: the import paths (serial, sharded, queue) ─────────────────────────

/// A corpus behind an `Arc` (the queue route needs one) and the estate it writes to. The scratch
/// directory, when there is one, is declared last so it is removed after the corpus closes.
pub(crate) struct SharedCorpus {
    pub(crate) corpus: Arc<Corpus>,
    pub(crate) storage: Arc<dyn Storage>,
    pub(crate) _scratch: Option<ScratchDir>,
}

/// A SQLite estate: the batch import takes the sharded route, and the queue mounts beside it.
pub(crate) fn shared_sqlite(tag: &str) -> SharedCorpus {
    let scratch = ScratchDir::new(tag);
    let storage = open_estate(&scratch);
    let corpus = Arc::new(Corpus::open(Arc::clone(&storage), EmbeddingModelConfig::Deterministic).expect("open corpus"));
    SharedCorpus { corpus, storage, _scratch: Some(scratch) }
}

/// An InMemory estate: the batch import takes the serial route, since only SQLite attaches shards.
pub(crate) fn shared_in_memory() -> SharedCorpus {
    let storage: Arc<dyn Storage> =
        Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory)));
    let corpus = Arc::new(Corpus::open(Arc::clone(&storage), EmbeddingModelConfig::Deterministic).expect("open corpus"));
    SharedCorpus { corpus, storage, _scratch: None }
}

/// The chunk rows of `source_id` on `storage`, all columns.
pub(crate) fn chunk_rows_on(storage: &Arc<dyn Storage>, source_id: &str) -> Vec<Row> {
    let predicate = StoragePredicate::Eq(Column::new("chunks", "source_id"), TypedValue::Text(source_id.into()));
    storage
        .row_store()
        .query("chunks", Some(&predicate), &[], None, None)
        .expect("read chunk rows")
        .into_iter()
        .map(|row| row.values)
        .collect()
}
