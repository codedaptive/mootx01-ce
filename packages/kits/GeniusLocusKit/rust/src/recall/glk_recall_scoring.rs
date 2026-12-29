// GLKRecallScoring: the scoring strategy applied after lane recall.

/// Scoring strategy applied after lane recall completes.
///
/// `Raw` returns hits in the order the active lane produced them with no
/// reranking. `Rrf` applies Reciprocal Rank Fusion across lanes.
/// `MatrixAware` enables the full weighted pipeline (matrix co-occurrence
/// + temporal, fieldFit, graph, preference signals). `Discriminative` is
/// RRF-based scoring with the dense-lane saturation discount applied to the
/// composite score; no matrix steer, fieldFit, graph, or preference signals
/// are applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GLKRecallScoring {
    /// No reranking: hits returned in the order the active lane produced them.
    Raw,
    /// Reciprocal Rank Fusion across multiple lanes.
    Rrf,
    /// Full weighted pipeline with matrix, fieldFit, graph, and preference signals.
    MatrixAware,
    /// RRF composite score scaled by the dense-lane saturation discount
    /// (`dense_discrimination_factor` ∈ [0, 1]). No matrix steer applied.
    /// When the dense lane is absent or contrastive (spread ≥ 0.15) the
    /// factor is 1.0 and the result is byte-identical to `Rrf`.
    Discriminative,
}

impl GLKRecallScoring {
    /// The strategy's name as the signal log's query header prints it.
    pub fn log_name(self) -> &'static str {
        match self {
            GLKRecallScoring::Raw => "raw",
            GLKRecallScoring::Rrf => "rrf",
            GLKRecallScoring::MatrixAware => "matrixAware",
            GLKRecallScoring::Discriminative => "discriminative",
        }
    }
}

impl GLKRecallScoring {
    pub fn raw_value(&self) -> &'static str {
        match self {
            Self::Raw           => "raw",
            Self::Rrf           => "rrf",
            Self::MatrixAware   => "matrixAware",
            Self::Discriminative => "discriminative",
        }
    }
}
