// feature_extractors/core_location_extractor_impl.rs
//
// Inherent impl of `CoreLocationExtractor`.

use substrate_types::simhash;
use substrate_types::hlc::HLC;

use super::quantize_geohash::quantize_geohash;
use super::{AmbientSampleRow, CoreLocationExtractor, CoreLocationSample, StreamSourceFlag};

impl<'a> CoreLocationExtractor<'a> {
    pub fn extract(&self, s: &CoreLocationSample, hlc: HLC, row_id: u128) -> AmbientSampleRow {
        let lat_q = (s.latitude * 1_000_000.0) as i64;
        let lon_q = (s.longitude * 1_000_000.0) as i64;
        let alt_q = s.altitude as i64;
        let geohash = quantize_geohash(s.latitude, s.longitude, 6);
        let subhashes = [
            (lat_q as u64).wrapping_mul(0x100000001B3),
            (lon_q as u64).wrapping_mul(0x100000001B3),
            alt_q as u64,
            substrate_types::fnv::hash64(&geohash),
        ];
        let fp = simhash::fingerprint_from_subhashes(&subhashes, self.hyperplanes);
        AmbientSampleRow {
            row_id, capture_hlc: hlc,
            stream_source: StreamSourceFlag::CoreLocation as u8,
            fingerprint: fp,
            lattice_udc: "914".to_string(),
            payload: Vec::new(),
        }
    }
}
