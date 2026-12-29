// feature_extractors/core_location_extractor.rs
//
// `CoreLocationExtractor`.

use substrate_types::hyperplane::HyperplaneFamily;

pub struct CoreLocationExtractor<'a> {
    pub hyperplanes: &'a [HyperplaneFamily; 4],
}
