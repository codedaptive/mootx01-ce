// One trait impl block of 158 lines kept whole under the small-files conversion's no-logic-change rule: Rust cannot split one trait impl across files.

use corpus_kit::{CorpusKitError, TrainableEmbeddingBasis};
use synapsekit::EmbeddingProvider;

use crate::random_indexing::RI_WINDOW;

use super::RandomIndexingProvider;

// MARK: - TrainableEmbeddingBasis

impl TrainableEmbeddingBasis for RandomIndexingProvider {
    /// Train the RI basis on a corpus of raw document texts.
    ///
    /// RI's `train` consumes a term slice per document, so each text is
    /// tokenized with the canonical `corpus_kit::default_keyword_tokens` — the
    /// SAME tokenizer `embed_float` uses — and fed to `train` at `RI_WINDOW`;
    /// `finalize` then fits the pooling state. This reproduces the exact state
    /// of `train` + `finalize` driven directly from token slices, so a basis
    /// serialized after `train_on_corpus` is byte-identical to the fixture
    /// whose corpus is the same texts tokenized.
    fn train_on_corpus(&mut self, texts: &[&str]) {
        for text in texts {
            let terms = corpus_kit::default_keyword_tokens(text);
            let term_refs: Vec<&str> = terms.iter().map(String::as_str).collect();
            self.train(&term_refs, RI_WINDOW);
        }
        self.finalize();
    }

    fn train_on_corpus_with_budget(&mut self, texts: &[&str], budget: &corpus_kit::RetrainingBudget) -> corpus_kit::RetrainingOutcome {
        use corpus_kit::{RetrainingOutcome, RetrainingSkipReason};
        if texts.len() > budget.max_documents {
            return RetrainingOutcome::Skipped(RetrainingSkipReason::DocumentLimit { actual: texts.len(), limit: budget.max_documents });
        }
        for text in texts {
            if let Some(reason) = budget.cancellation_reason() { return RetrainingOutcome::Skipped(reason); }
            let terms = corpus_kit::default_keyword_tokens(text);
            let refs: Vec<&str> = terms.iter().map(String::as_str).collect();
            self.train(&refs, RI_WINDOW);
        }
        if let Some(reason) = budget.cancellation_reason() { return RetrainingOutcome::Skipped(reason); }
        self.finalize();
        budget.cancellation_reason().map_or(RetrainingOutcome::Completed, RetrainingOutcome::Skipped)
    }

    /// Streamed-training page: the same per-text accumulation
    /// `train_on_corpus` runs, finalization deferred to `finalize_training`.
    fn accumulate_training(&mut self, texts: &[&str]) {
        for text in texts {
            let terms = corpus_kit::default_keyword_tokens(text);
            let term_refs: Vec<&str> = terms.iter().map(String::as_str).collect();
            self.train(&term_refs, RI_WINDOW);
        }
    }

    fn finalize_training(&mut self) {
        self.finalize();
    }

    /// Serialize the finalized RI basis, surfaced through the seam.
    fn serialize_basis(&self) -> Vec<u8> {
        RandomIndexingProvider::serialize_basis(self)
    }

    /// Reconstruct a fresh `RandomIndexingProvider` from a basis blob, boxed.
    /// Delegates to `from_serialized_basis`; a codec error maps to
    /// `CorpusKitError::DecodingFailure`.
    fn reconstruct_basis(
        &self,
        basis: &[u8],
    ) -> Result<Box<dyn EmbeddingProvider>, CorpusKitError> {
        let provider = RandomIndexingProvider::from_serialized_basis(basis)
            .map_err(|e| CorpusKitError::DecodingFailure(e.to_string()))?;
        Ok(Box::new(provider))
    }

    /// Release the in-memory vocab and the pooling fit to free heap.
    fn release_basis(&mut self) {
        self.vocab.clear();
        self.vocab.shrink_to_fit();
        self.idf_table.clear();
        self.idf_table.shrink_to_fit();
        self.mean_direction = Vec::new();
        self.is_finalized = false;
    }

    /// Reconstruct a fresh RI provider from a basis blob, boxed as TRAINABLE so
    /// `Corpus` can rebuild a from-scratch trainable provider for `reindex` /
    /// first-ingest (train_on_corpus is additive — see the trait doc). Same
    /// `from_serialized_basis` constructor as `reconstruct_basis`.
    fn reconstruct_trainable_basis(
        &self,
        basis: &[u8],
    ) -> Result<Box<dyn TrainableEmbeddingBasis>, CorpusKitError> {
        let provider = RandomIndexingProvider::from_serialized_basis(basis)
            .map_err(|e| CorpusKitError::DecodingFailure(e.to_string()))?;
        Ok(Box::new(provider))
    }

    /// Fold one chunk into the accumulated context vectors and document
    /// frequencies. RI's accumulation consumes a term slice, so the text is
    /// tokenized with the canonical `default_keyword_tokens` and folded at
    /// `RI_WINDOW` — the same per-document step `train_on_corpus` runs, minus
    /// the finalize.
    fn add_to_counts(&mut self, text: &str) {
        let terms = corpus_kit::default_keyword_tokens(text);
        let term_refs: Vec<&str> = terms.iter().map(String::as_str).collect();
        self.train(&term_refs, RI_WINDOW);
    }

    /// Serialize the maintained state (RICT counts codec), surfaced through
    /// the seam.
    fn serialize_counts(&self) -> Vec<u8> {
        RandomIndexingProvider::serialize_counts(self)
    }

    /// Restore the maintained state; a codec error maps to
    /// `CorpusKitError::DecodingFailure`.
    fn restore_counts(&mut self, bytes: &[u8]) -> Result<(), CorpusKitError> {
        RandomIndexingProvider::restore_counts(self, bytes)
            .map_err(|e| CorpusKitError::DecodingFailure(e.to_string()))
    }

    /// RandomIndexing is the provider whose counts scale with vocabulary, so it
    /// is the one that overrides the decomposition seam.
    fn decompose_counts(&self) -> Option<(Vec<u8>, Vec<(String, Vec<u8>)>)> {
        Some(RandomIndexingProvider::decompose_counts(self))
    }

    fn restore_counts_from_parts(
        &mut self,
        header: &[u8],
        terms: &[(String, Vec<u8>)],
    ) -> Result<(), CorpusKitError> {
        RandomIndexingProvider::restore_counts_from_parts(self, header, terms)
            .map_err(|e| CorpusKitError::DecodingFailure(e.to_string()))
    }

    /// Maintained vocabulary size for the growth trigger.
    fn counts_vocabulary_size(&self) -> usize {
        self.vocab.len()
    }

    fn counts_contains_term(&self, term: &str) -> bool {
        self.vocab.contains_key(term)
    }

    /// Derive the serving basis from restored counts: the RICT payload holds
    /// the complete accumulated state (context vectors, document frequencies,
    /// document count), and `finalize` is a pure function of it, so the basis
    /// it fits is byte-identical to one trained from scratch over the same
    /// accumulated corpus. Returns `true`.
    fn finalize_from_counts(&mut self) -> bool {
        self.finalize();
        true
    }

    /// RI float accumulation is NOT commutative: context vectors
    /// are running f32 sums, and IEEE 754 f32 addition is not associative.
    /// Folding additional texts into restored counts in a different order from the
    /// original corpus changes the byte output of `serialize_basis`. Therefore
    /// delta-fold after restore is unsupported for RI; the counts path is
    /// restore-only with an EMPTY delta. Use `train_on_corpus` from scratch for
    /// any fold that changes document order.
    fn counts_delta_fold_safe(&self) -> bool {
        false
    }
}
