// distillation/noop_extractor.rs
//
// The `noop_extractor` function.

/// No-op feature extractor stub. Returns an empty feature list for every
/// (memory, feature_type) pair. Pass explicitly to distill_cluster for tests
/// that verify pass-through fields without exercising the HMM extraction path.
pub fn noop_extractor(
    _memory: &str,
    _feature_type: substrate_ml::typed_decay_weighting::DistillationFeatureType,
) -> Vec<substrate_ml::distillation_scorer::ExtractedFeature> {
    vec![]
}
