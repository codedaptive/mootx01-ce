// RecallLane: the recall lane a `RecallLaneUnavailable` error names (Swift `RecallLane`).

/// Identifies a recall lane that is not available in this version.
///
/// Carried by `VerbDispatchError::RecallLaneUnavailable` so callers can
/// branch on the specific missing lane without string matching.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecallLane {
    /// The CorpusKit BM25 + vector lane.
    Corpus,
    /// The standalone vector similarity lane.
    Vector,
    /// The matrix co-occurrence / temporal signal lane. UnionBest's step 5.6
    /// (`recall_union_best.rs`) fills the matrix columns when a MatrixTier is
    /// registered and the request has bitmap predicates; without a tier those
    /// columns stay zero. Hybrid and CorpusOnly with `MatrixAware` fall back to RRF
    /// and record a degraded stage. No path raises `RecallLaneUnavailable` for it.
    Matrix,
}

impl RecallLane {
    /// The lane's name as Swift's `RecallLane.rawValue` spells it; error texts print it.
    pub fn raw_value(self) -> &'static str {
        match self {
            Self::Corpus => "corpus",
            Self::Vector => "vector",
            Self::Matrix => "matrix",
        }
    }
}
