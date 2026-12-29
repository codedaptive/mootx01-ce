use super::LsaProvider;

impl LsaProvider {
    // MARK: Public accessors

    /// Number of training documents.
    pub fn document_count(&self) -> usize {
        self.counts.document_count()
    }

    /// Vocabulary size.
    pub fn vocabulary_size(&self) -> usize {
        self.counts.vocabulary_size()
    }

    /// True if `finalize()` has been called with at least one document.
    pub fn is_finalized(&self) -> bool {
        !self.vt.is_empty()
    }

    /// Effective SVD rank after `finalize()`.
    pub fn effective_rank(&self) -> usize {
        self.effective_rank
    }
}
