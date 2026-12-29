use corpus_kit::{CorpusKitError, RetrainingBudget, RetrainingOutcome, RetrainingSkipReason, TrainableEmbeddingBasis};
use synapsekit::EmbeddingProvider;

use super::LsaProvider;

// MARK: - TrainableEmbeddingBasis

impl TrainableEmbeddingBasis for LsaProvider {
    /// Train the LSA basis on a corpus of raw document texts.
    ///
    /// LSA's `train` consumes a raw document per call (it tokenizes internally
    /// via the shared `TermDocumentCounts` builder, which uses
    /// `default_keyword_tokens`), so each text is passed through unchanged — one
    /// document column per text. The `finalize` pass then computes the TF-IDF
    /// matrix and runs the deterministic Jacobi SVD. This reproduces the exact
    /// trained+finalized state of per-document `train` + `finalize`, so a basis
    /// serialized after `train_on_corpus` is byte-identical to the shared fixture
    /// trained on the same texts.
    fn train_on_corpus(&mut self, texts: &[&str]) {
        for text in texts {
            self.train(text);
        }
        self.finalize();
    }

    fn train_on_corpus_with_budget(&mut self, texts: &[&str], budget: &RetrainingBudget) -> RetrainingOutcome {
        if texts.len() > budget.max_documents {
            return RetrainingOutcome::Skipped(RetrainingSkipReason::DocumentLimit { actual: texts.len(), limit: budget.max_documents });
        }
        if let Some(reason) = budget.cancellation_reason() { return RetrainingOutcome::Skipped(reason); }
        for text in texts {
            if let Some(reason) = budget.cancellation_reason() { return RetrainingOutcome::Skipped(reason); }
            self.train(text);
        }
        self.finalize_with_budget(budget)
    }

    /// Streamed-training page: the same per-document accumulation
    /// `train_on_corpus` runs, finalization deferred to `finalize_training`.
    fn accumulate_training(&mut self, texts: &[&str]) {
        for text in texts {
            self.train(text);
        }
    }

    fn finalize_training(&mut self) {
        self.finalize();
    }

    /// Serialize the finalized LSA basis (basis codec), surfaced through the seam.
    fn serialize_basis(&self) -> Vec<u8> {
        LsaProvider::serialize_basis(self)
    }

    /// Reconstruct a fresh `LsaProvider` from a basis blob, boxed. Delegates to
    /// `from_serialized_basis`; a codec error maps to
    /// `CorpusKitError::DecodingFailure`.
    fn reconstruct_basis(
        &self,
        basis: &[u8],
    ) -> Result<Box<dyn EmbeddingProvider>, CorpusKitError> {
        let provider = LsaProvider::from_serialized_basis(basis)
            .map_err(|e| CorpusKitError::DecodingFailure(e.to_string()))?;
        Ok(Box::new(provider))
    }

    fn release_basis(&mut self) {
        self.idf_weights = Vec::new();
        self.u = Vec::new();
        self.vt = Vec::new();
        self.sigma = Vec::new();
        self.doc_vecs = Vec::new();
    }

    /// Reconstruct a fresh LSA provider from a basis blob, boxed as TRAINABLE so
    /// `Corpus` can rebuild a from-scratch trainable provider for `reindex` /
    /// first-ingest (train_on_corpus is additive — see the trait doc). Same
    /// `from_serialized_basis` constructor as `reconstruct_basis`.
    fn reconstruct_trainable_basis(
        &self,
        basis: &[u8],
    ) -> Result<Box<dyn TrainableEmbeddingBasis>, CorpusKitError> {
        let provider = LsaProvider::from_serialized_basis(basis)
            .map_err(|e| CorpusKitError::DecodingFailure(e.to_string()))?;
        Ok(Box::new(provider))
    }

    /// Fold one chunk into the maintained vocab + document-count anchor. LSA's
    /// heavy TF/DF inputs are re-derived by re-tokenizing at refactor, so the
    /// anchor is accumulated through `add_document_for_counts_anchor` — O(vocab)
    /// state, not the O(corpus) a full `train` per chunk would retain.
    fn add_to_counts(&mut self, text: &str) {
        self.counts.add_document_for_counts_anchor(text);
    }

    /// Serialize the maintained counts (counts codec), surfaced through the
    /// seam.
    fn serialize_counts(&self) -> Vec<u8> {
        LsaProvider::serialize_counts(self)
    }

    /// Restore maintained counts; a codec error maps to
    /// `CorpusKitError::DecodingFailure`.
    fn restore_counts(&mut self, bytes: &[u8]) -> Result<(), CorpusKitError> {
        LsaProvider::restore_counts(self, bytes)
            .map_err(|e| CorpusKitError::DecodingFailure(e.to_string()))
    }

    /// Maintained vocabulary size for the growth trigger.
    fn counts_vocabulary_size(&self) -> usize {
        self.counts.vocabulary_size()
    }

    fn counts_contains_term(&self, term: &str) -> bool {
        self.counts.vocab.contains_key(term)
    }

    /// LSA maintained counts hold only the vocabulary (term set) and document-count
    /// trigger anchors — NOT the per-document TF rows that drive the TF-IDF matrix
    /// factorization. Those rows are deliberately not persisted; they are re-tokenized
    /// from corpus text at refactor time. Without the TF rows, no counts-only basis
    /// derivation is possible.
    /// The explicit `false` override makes the insufficiency visible at the impl, not just in the trait default.
    fn finalize_from_counts(&mut self) -> bool {
        false
    }
}
