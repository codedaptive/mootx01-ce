// typed_decay_weighting/distillation_feature_type_impl.rs
//
// Inherent impl of `DistillationFeatureType`.

use super::DistillationFeatureType;

impl DistillationFeatureType {
    /// Canonical uppercase tag.
    pub fn as_str(&self) -> &'static str {
        match self {
            DistillationFeatureType::Entity    => "ENT",
            DistillationFeatureType::Relation  => "REL",
            DistillationFeatureType::Temporal  => "TMP",
            DistillationFeatureType::Numerical => "NUM",
        }
    }

    /// Exponential decay rate λ for this feature type.
    /// Higher λ means faster staleness. Values from SUBSTRATEML_SPEC § 5.24.1.
    pub fn decay_lambda(&self) -> f32 {
        match self {
            DistillationFeatureType::Entity    => 0.1,
            DistillationFeatureType::Relation  => 0.2,
            DistillationFeatureType::Temporal  => 0.5,
            DistillationFeatureType::Numerical => 0.8,
        }
    }
}
