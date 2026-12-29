//! `EstateCoordinator::register_corpus`: Wire a `Corpus` into the scored-recall BM25 lane for
//! `handle`.

use super::*;

impl EstateCoordinator {
    /// Wire a `Corpus` into the scored-recall BM25 lane for `handle`.
    ///
    /// Activates the BM25 recall lane in `recall_scored` for Hybrid,
    /// CorpusOnly, and UnionBest modes. Replaces any corpus already registered
    /// for this handle (idempotent).
    ///
    /// Refuses an engine that is not attached with the whole-content index
    /// unit with `CorpusModeViolation`, before any write: on refusal a corpus
    /// already registered for `handle` stays registered.
    pub fn register_corpus(
        &mut self,
        handle: &EstateHandle,
        corpus: Arc<CorpusContentEngine>,
    ) -> Result<(), GeniusLocusKitError> {
        let engine_mode = corpus.engine_mode();
        crate::require_attached_whole_content::require_attached_whole_content(
            engine_mode.mode(),
            engine_mode.index_unit(),
        )?;
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        self.install_wing_lexicon_mutation_observer(handle, &corpus);
        self.corpus_kits.insert(*handle, corpus);
        Ok(())
    }
}
