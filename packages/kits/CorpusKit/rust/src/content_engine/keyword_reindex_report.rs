// keyword_reindex_report.rs: `KeywordReindexReport`, what a keyword-only reindex did.

/// What a keyword-only reindex (`CorpusContentEngine::reindex_keywords`) did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KeywordReindexReport {
    /// Records whose BM25 document was rebuilt.
    pub reindexed: usize,
    /// Checkpointed content IDs the source no longer answers (left as they are).
    pub missing: usize,
}
