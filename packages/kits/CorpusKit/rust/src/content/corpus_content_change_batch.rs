// corpus_content_change_batch.rs: `CorpusContentChangeBatch`, one page of the change feed.

use super::CorpusContentChange;

/// One page of the change feed. `next_cursor` resumes enumeration exactly
/// after the last change; a page is stable — re-reading the same cursor
/// returns the same changes in the same order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CorpusContentChangeBatch {
    pub changes: Vec<CorpusContentChange>,
    /// Opaque resume cursor; present iff `changes` is non-empty. None as
    /// `since` starts from the beginning of the feed.
    pub next_cursor: Option<String>,
}

impl CorpusContentChangeBatch {
    pub fn empty() -> Self {
        CorpusContentChangeBatch::default()
    }
}
