// feature_extractors/event_kit_extractor.rs
//
// `EventKitExtractor`.

use substrate_types::hyperplane::HyperplaneFamily;

pub struct EventKitExtractor<'a> {
    pub hyperplanes: &'a [HyperplaneFamily; 4],
}
