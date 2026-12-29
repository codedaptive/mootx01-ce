// distillation_scorer/extracted_feature_impl.rs
//
// Inherent impl of `ExtractedFeature`: its two constructors.

use crate::typed_decay_weighting::DistillationFeatureType;

use super::ExtractedFeature;

impl ExtractedFeature {
    /// Initialize with a document frequency; weighted_doc_frequency defaults to
    /// doc_frequency and structural_score defaults to 0 (populated by
    /// compute_structural_scores). `display` defaults to `value` — the surface
    /// form equals the grouping key when no distinct surface is supplied.
    pub fn new(feature_type: DistillationFeatureType, value: impl Into<String>, doc_frequency: f32) -> Self {
        let value = value.into();
        let display = value.clone();
        Self {
            feature_type,
            value,
            display,
            doc_frequency,
            weighted_doc_frequency: doc_frequency,
            structural_score: 0.0,
        }
    }

    /// Initialize with a distinct human-readable `display` surface form that
    /// differs from the stemmed grouping `value`. Used by the HMM feature
    /// extractor: `value = stem(token)`, `display = lowercased token`.
    pub fn new_with_display(
        feature_type: DistillationFeatureType,
        value: impl Into<String>,
        doc_frequency: f32,
        display: impl Into<String>,
    ) -> Self {
        Self {
            feature_type,
            value: value.into(),
            display: display.into(),
            doc_frequency,
            weighted_doc_frequency: doc_frequency,
            structural_score: 0.0,
        }
    }
}
