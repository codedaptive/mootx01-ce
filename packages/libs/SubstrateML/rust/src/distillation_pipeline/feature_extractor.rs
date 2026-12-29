// distillation_pipeline/feature_extractor.rs
//
// `FeatureExtractor`: the injected feature extraction function type.

use crate::distillation_scorer::ExtractedFeature;
use crate::typed_decay_weighting::DistillationFeatureType;

// MARK: - Feature extractor type alias

/// Injected feature extraction function. Called once per (memory text, feature type) pair.
/// Returns extracted features; doc_frequency field is ignored (computed by pipeline).
/// Use a function pointer — closures are boxed at the call site if captures are needed.
pub type FeatureExtractor = fn(&str, DistillationFeatureType) -> Vec<ExtractedFeature>;
