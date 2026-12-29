// RecallSignal: one signal of the needs table.

/// One signal of the needs table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RecallSignal {
    Locus, Bm25, Hamming, Dense, Fingerprint, Graph,
    Matrix, GraphScore, Preference, Span, Cross, Ratings, Bodies,
}

impl RecallSignal {
    /// The `LANE_RANK_KEYS` entry a proposing lane writes its ranks under
    /// (the fingerprint lane merges into the Hamming list); `None` for the
    /// non-proposing signals.
    pub fn lane_rank_key(self) -> Option<&'static str> {
        match self {
            RecallSignal::Locus => Some("locus"),
            RecallSignal::Bm25 => Some("bm25"),
            RecallSignal::Hamming | RecallSignal::Fingerprint => Some("hamming"),
            RecallSignal::Dense => Some("dense"),
            RecallSignal::Graph => Some("graph"),
            _ => None,
        }
    }
}
