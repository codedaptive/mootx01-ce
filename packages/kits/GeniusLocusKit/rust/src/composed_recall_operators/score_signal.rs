// ScoreSignal: a per-unit score signal and its column name.

use serde::{Deserialize, Serialize};

/// A per-unit score signal. `name()` is the score column's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScoreSignal {
    /// CorpusKit BM25 over the members, scoped to them.
    Bm25,
    /// The best span cosine per member from the resident span vectors.
    Span,
    /// Membership in the memories of the facts the query matches.
    Fact,
}

impl ScoreSignal {
    /// The score column's name: `bm25`, `span` or `fact`.
    pub fn name(self) -> &'static str {
        match self {
            ScoreSignal::Bm25 => "bm25",
            ScoreSignal::Span => "span",
            ScoreSignal::Fact => "fact",
        }
    }
}
