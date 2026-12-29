// intake/await_encode_drain.rs — blocks until the estate's corpus ingest queue
// has drained.
use super::verb_fail::verb_fail;
use crate::coordinator::{EstateCoordinator, VerbDispatchError};
use crate::handle::EstateHandle;

impl EstateCoordinator {
    // MARK: - awaitEncodeDrain (P5 consumer)

    /// Block until the estate's Corpus ingest queue has fully drained — every
    /// enqueued drawer ingested and replied — then return. Delegates to
    /// `CorpusContentEngine::await_ingest_drain` (the encode pipeline lives in
    /// CorpusKit), whose wait is a 30-second no-progress window, not a total
    /// deadline. Returns immediately if no Corpus is registered (e.g. a
    /// LocusOnly estate). A stalled drain surfaces as `CorpusKitError::DrainTimeout
    /// { pending, in_flight }`, wrapped in the returned `VerbDispatchError`.
    pub fn await_encode_drain(&mut self, handle: &EstateHandle) -> Result<(), VerbDispatchError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        match self.corpus_for(handle) {
            Some(corpus) => corpus
                .await_ingest_drain()
                .map_err(|e| verb_fail("awaitEncodeDrain", format!("await_ingest_drain failed: {e}"))),
            None => Ok(()),
        }
    }
}
