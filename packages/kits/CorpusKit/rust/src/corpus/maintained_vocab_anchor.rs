// maintained_vocab_anchor.rs: `Corpus::maintained_vocab_anchor`, the maintained vocabulary-growth anchor.

use super::*;

impl Corpus {
    /// The maximum maintained vocabulary size across all trainable slots — the
    /// cheap anchor the autonomic governor's vocab-growth retrain trigger reads
    /// Returns 0 when no trainable slot is present, so the trigger
    /// never fires for a non-trainable corpus. Reads the in-memory accumulators
    /// (current as of the last folded chunk).
    pub fn maintained_vocab_anchor(&self) -> CorpusKitResult<usize> {
        let mut max_vocab = 0usize;
        for slot in &self.slots {
            let guard = slot.counts.lock().map_err(|_| {
                CorpusKitError::StoreUnavailable("counts accumulator lock poisoned".into())
            })?;
            if let Some(state) = guard.as_ref() {
                max_vocab = max_vocab.max(state.accumulator.counts_vocabulary_size());
            }
        }
        Ok(max_vocab)
    }
}
