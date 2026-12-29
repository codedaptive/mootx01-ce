// train_and_persist_basis_with_budget.rs: `Corpus::train_and_persist_basis_with_budget`, trains and persists one slot's basis under a budget.

use super::*;

impl Corpus {
    pub(super) fn train_and_persist_basis_with_budget(
        &self, slot_index: usize, chunks: &[Chunk], now_secs: i64, budget: &RetrainingBudget,
    ) -> CorpusKitResult<RetrainingOutcome> {
        let Some(fresh_blob) = self.slots[slot_index].fresh_basis_blob.as_ref() else {
            // Defensive: only invoked when this slot's fresh_basis_blob is Some.
            // Nothing to train otherwise.
            return Ok(RetrainingOutcome::Completed);
        };
        // Reconstruct a fresh trainable provider from the empty-basis blob, train
        // it from scratch, then install it as this slot's live serving provider.
        // Reconstruct via the maintained-counts ACCUMULATOR, not the serving
        // handle: after a reopen the serving handle is `Plain`, and Rust cannot
        // downcast a `Box<dyn EmbeddingProvider>` back to trainable. The accumulator
        // is always trainable for a slot whose `fresh_basis_blob` is Some, so it is
        // the reliable trainable witness.
        let mut trained = {
            let guard = self.slots[slot_index]
                .counts
                .lock()
                .map_err(|_| CorpusKitError::StoreUnavailable("counts accumulator lock poisoned".into()))?;
            let state = guard.as_ref().ok_or_else(|| {
                CorpusKitError::NotTrainable(
                    "slot has no counts accumulator — basis seam invariant violated".into(),
                )
            })?;
            state.accumulator.reconstruct_trainable_basis(fresh_blob)?
        };
        let texts: Vec<&str> = chunks.iter().map(|c| c.text.as_str()).collect();
        let outcome = trained.train_on_corpus_with_budget(&texts, budget);
        if outcome != RetrainingOutcome::Completed { return Ok(outcome); }
        let blob = trained.serialize_basis();
        let model_id = trained.model_id().to_string();
        let model_version = trained.model_version().to_string();
        // Install the trained provider as this slot's live serving provider.
        {
            let mut guard = self.slots[slot_index]
                .handle
                .lock()
                .map_err(|_| CorpusKitError::StoreUnavailable("provider lock poisoned".into()))?;
            *guard = ProviderHandle::Trainable(trained);
        }
        self.basis_store.upsert(&PersistedBasis {
            model_id,
            model_version,
            basis: blob,
            trained_at_secs: now_secs,
            trained_chunk_count: chunks.len(),
        })?;
        Ok(RetrainingOutcome::Completed)
    }
}
