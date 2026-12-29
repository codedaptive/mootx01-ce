// corpus_index_state_store.rs: `CorpusIndexStateStore`, its constructor and the checkpoint-read counter.

use persistence_kit::Storage;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// Durable store over `corpus_index_state` and the `corpus_bitmap_generation`
/// singleton (the global basis-generation counter for coverage invalidation).
pub struct CorpusIndexStateStore {
    pub(super) storage: Arc<dyn Storage>,
    /// Statements issued by the checkpoint read paths (`state`, `states_for`).
    /// A test seam: a drained batch must cost one batched read per chunk of
    /// `IN_LIST_CHUNK_SIZE` ids, not one statement per record.
    pub(super) state_read_statements: AtomicU64,
}

impl CorpusIndexStateStore {
    pub fn new(storage: Arc<dyn Storage>) -> Self {
        CorpusIndexStateStore { storage, state_read_statements: AtomicU64::new(0) }
    }

    /// How many checkpoint-read statements this store has issued.
    pub fn state_read_statements(&self) -> u64 {
        self.state_read_statements.load(Ordering::Relaxed)
    }
}
