// delta_feature_extractor/delta_analysis.rs
//
// `DeltaAnalysis`: the output of one delta analysis pass.

use super::DeltaType;

/// Output of a single delta feature analysis pass.
/// `slope` is Some only for MONOTONE sequences (average rate of change).
/// `confidence` is a simplified estimate; DistillationPipeline applies full
/// temporal weighting via TypedDecayWeighting before scoring.
#[derive(Debug, Clone, PartialEq)]
pub struct DeltaAnalysis {
    pub delta_type: DeltaType,
    /// Most recent value in the sequence (string-encoded for categorical;
    /// Swift `Double.description` form for numerical, see `swift_double_description`).
    pub terminal_value: String,
    /// Consecutive-run score. C = k / M for categorical CONVERGENT and DIVERGENT,
    /// where k = consecutive trailing observations matching terminal_value.
    /// 1.0 for STATIC and numerical MONOTONE; 0.0 for OSCILLATING (both paths)
    /// and numerical DIVERGENT.
    pub convergence_score: f32,
    /// Average rate of change across differences. Some only when delta_type == Monotone.
    pub slope: Option<f32>,
    /// Confidence: 1.0 for STATIC (both paths); C for categorical CONVERGENT;
    /// decay_lambda for numerical MONOTONE; 0.0 for OSCILLATING and DIVERGENT.
    pub confidence: f32,
}
