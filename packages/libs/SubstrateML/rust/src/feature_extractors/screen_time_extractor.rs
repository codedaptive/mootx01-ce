// feature_extractors/screen_time_extractor.rs
//
// `ScreenTimeExtractor`.

use substrate_types::hyperplane::HyperplaneFamily;

pub struct ScreenTimeExtractor<'a> {
    pub hyperplanes: &'a [HyperplaneFamily; 4],
}
