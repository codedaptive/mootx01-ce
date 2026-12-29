// feature_extractors/screen_time_extractor_impl.rs
//
// Inherent impl of `ScreenTimeExtractor`.

use substrate_types::simhash;
use substrate_types::hlc::HLC;

use super::{AmbientSampleRow, ScreenTimeExtractor, ScreenTimeSample, StreamSourceFlag};

impl<'a> ScreenTimeExtractor<'a> {
    pub fn extract(&self, s: &ScreenTimeSample, hlc: HLC, row_id: u128) -> AmbientSampleRow {
        let subhashes = [
            substrate_types::fnv::hash64(&s.app_bundle_id),
            substrate_types::fnv::hash64(&s.category_identifier),
            s.usage_seconds as u64,
            (s.pickups as u64).wrapping_mul(0x100).wrapping_add(s.notifications as u64),
        ];
        let fp = simhash::fingerprint_from_subhashes(&subhashes, self.hyperplanes);
        AmbientSampleRow {
            row_id, capture_hlc: hlc,
            stream_source: StreamSourceFlag::ScreenTime as u8,
            fingerprint: fp,
            lattice_udc: "004.5".to_string(),
            payload: Vec::new(),
        }
    }
}
