// train_and_persist_basis.rs: `Corpus::train_and_persist_basis`, trains and persists one slot's basis.

use super::*;

impl Corpus {
    /// Train a FRESH provider on the given chunks' texts and persist the
    /// serialized basis. Shared by `reindex` and the first-ingest auto-train.
    ///
    /// Reconstructs a fresh (untrained) trainable provider from `fresh_basis_blob`
    /// via the seam's `reconstruct_trainable_basis`, trains it from scratch on the
    /// chunk texts, installs it as the live provider, and UPSERTs the resulting
    /// basis keyed by (model_id, model_version). Training fresh — not in place —
    /// guarantees the additive `train_on_corpus` starts from scratch, so the
    /// basis is the canonical from-scratch one and reindex is idempotent. Precondition:
    /// `fresh_basis_blob` is `Some` (the caller checks this).
    pub(super) fn train_and_persist_basis(
        &self,
        slot_index: usize,
        chunks: &[Chunk],
        now_secs: i64,
    ) -> CorpusKitResult<()> {
        self.train_and_persist_basis_with_budget(slot_index, chunks, now_secs, &RetrainingBudget::unbounded()).map(|_| ())
    }
}
