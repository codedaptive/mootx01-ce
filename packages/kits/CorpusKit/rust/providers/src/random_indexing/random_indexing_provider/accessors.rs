use super::RandomIndexingProvider;

impl RandomIndexingProvider {
    // MARK: - Vocabulary access (for conformance tests)

    /// Return the raw (unnormalised) context vector for a term, or `None`
    /// if the term is OOV. Used by conformance tests to verify index vector
    /// accumulation without triggering the full embed pipeline.
    pub fn context_vector_for_term(&self, term: &str) -> Option<&Vec<f32>> {
        self.vocab.get(&term.to_lowercase())
    }

    /// The fitted smoothed IDF weight of a vocabulary term, or `None` when
    /// the term is OOV or the basis is not finalized. Conformance accessor.
    pub fn inverse_document_frequency_for_term(&self, term: &str) -> Option<f32> {
        self.idf_table.get(&term.to_lowercase()).copied()
    }

    /// The fitted unit corpus-mean direction (D long), or empty when the
    /// basis is not finalized or no term contributed. Conformance accessor.
    pub fn corpus_mean_direction(&self) -> &[f32] {
        &self.mean_direction
    }

    /// The current trained vocabulary size.
    pub fn vocabulary_size(&self) -> usize {
        self.vocab.len()
    }

    /// Number of documents folded by `train` (the IDF corpus size N).
    pub fn document_count(&self) -> usize {
        self.counts.document_count()
    }
}
