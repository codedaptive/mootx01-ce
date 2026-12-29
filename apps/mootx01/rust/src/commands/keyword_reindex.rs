//! commands/keyword_reindex.rs — what the `ssc-facts-backfill` step's keyword
//! reindex payment reports back.

/// What a keyword reindex rebuilt: drawers reindexed, and indexed ids whose
/// source row was missing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeywordReindex {
    /// Drawers whose keyword (BM25) document was rebuilt.
    pub reindexed: usize,
    /// Indexed ids whose source row was missing.
    pub missing: usize,
}
