//! `EstateCoordinator::register_corpus_index_state`: Register the index state of `handle`'s Corpus:
//! the `corpus_index_state` table on the storage the Corpus was opened over.

use super::*;

impl EstateCoordinator {
    /// Register the index state of `handle`'s Corpus: the `corpus_index_state`
    /// table on the storage the Corpus was opened over. Every shared-VectorStore
    /// read of the estate then drops what CorpusKit has tombstoned.
    pub(crate) fn register_corpus_index_state(
        &mut self,
        handle: &EstateHandle,
        index_state: Arc<corpus_kit::CorpusIndexStateStore>,
    ) {
        // A recall's cached fetch never outlives this change.
        self.bump_recall_generation(handle);
        self.corpus_index_states.insert(*handle, index_state);
    }
}
