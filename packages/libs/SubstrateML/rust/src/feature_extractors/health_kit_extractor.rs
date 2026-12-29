// feature_extractors/health_kit_extractor.rs
//
// `HealthKitExtractor`.

use substrate_types::hyperplane::HyperplaneFamily;

pub struct HealthKitExtractor<'a> {
    pub hyperplanes: &'a [HyperplaneFamily; 4],
}
