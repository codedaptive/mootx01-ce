// distillation_scorer/extracted_feature.rs
//
// `ExtractedFeature`: one cluster feature with its frequency and structural metrics.

use crate::typed_decay_weighting::DistillationFeatureType;

// MARK: - Types

/// A feature extracted from a cluster of memories, annotated with frequency
/// and structural metrics. The distillation pipeline operates on arrays of these.
#[derive(Debug, Clone, PartialEq)]
pub struct ExtractedFeature {
    /// Semantic type of the feature (entity, relation, temporal, numerical).
    pub feature_type: DistillationFeatureType,
    /// Canonical grouping key — the STEMMED feature value. Morphological variants
    /// (migrate / migrates / migration) share one stem, so they accumulate one df
    /// and one fingerprint bit. Vocabulary dedup, the incidence matrix, df/PMI,
    /// and the feature fingerprint all key off `value`.
    pub value: String,
    /// Human-readable surface form rendered in the factoid prose (the original
    /// lowercased token, e.g. "migration" for the stem "migrat"). When several
    /// surface forms share a stem, the first-encountered surface is used. Defaults
    /// to `value` when no distinct surface is supplied.
    pub display: String,
    /// Fraction of cluster memories that contain this feature: df(f) = (1/M) × Σ X_{ij}.
    pub doc_frequency: f32,
    /// Temporally-weighted document frequency df_w, per §5. Equals doc_frequency
    /// when memory timestamps are unavailable (uniform weighting).
    pub weighted_doc_frequency: f32,
    /// Structural score σ(f) = df × (1 − H(df)), set by compute_structural_scores.
    /// Rewards features appearing often and consistently; near-zero for borderline features.
    pub structural_score: f32,
}
