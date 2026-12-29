// feature_extractors/health_kit_extractor_impl.rs
//
// Inherent impl of `HealthKitExtractor`.

use substrate_types::simhash;
use substrate_types::hlc::HLC;

use super::{AmbientSampleRow, encode_payload, HealthKitExtractor, HealthKitSample, StreamSourceFlag};

impl<'a> HealthKitExtractor<'a> {
    pub fn extract(&self, s: &HealthKitSample, hlc: HLC, row_id: u128) -> AmbientSampleRow {
        let subhashes = [
            substrate_types::fnv::hash64(&s.quantity_type),
            (s.value * 1_000_000.0) as i64 as u64,
            (s.end_date * 1000.0) as i64 as u64,
            substrate_types::fnv::hash64(&s.source_device),
        ];
        let fp = simhash::fingerprint_from_subhashes(&subhashes, self.hyperplanes);
        let payload = encode_payload(&[
            ("type", &s.quantity_type),
            ("value", &s.value.to_string()),
            ("unit", &s.unit),
            ("src", &s.source_device),
        ]);
        AmbientSampleRow {
            row_id, capture_hlc: hlc,
            stream_source: StreamSourceFlag::HealthKit as u8,
            fingerprint: fp,
            lattice_udc: "613.71".to_string(),
            payload,
        }
    }
}
