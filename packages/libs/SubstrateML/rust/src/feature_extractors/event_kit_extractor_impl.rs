// feature_extractors/event_kit_extractor_impl.rs
//
// Inherent impl of `EventKitExtractor`.

use substrate_types::simhash;
use substrate_types::hlc::HLC;

use super::{AmbientSampleRow, EventKitExtractor, EventKitSample, StreamSourceFlag};

// FNV-1a comes from `substrate_types::fnv::hash64` (I-25). The bare prime
// `0x100000001B3` in the attendee combiner below is the FNV-1a 64-bit prime,
// used as a custom mixing constant rather than as part of a string hash.

impl<'a> EventKitExtractor<'a> {
    pub fn extract(&self, s: &EventKitSample, hlc: HLC, row_id: u128) -> AmbientSampleRow {
        let mut att_hash: u64 = 0xCBF29CE484222325;
        let mut sorted = s.attendees.clone();
        sorted.sort();
        for a in &sorted {
            att_hash ^= substrate_types::fnv::hash64(a);
            att_hash = att_hash.wrapping_mul(0x100000001B3);
        }
        let subhashes = [
            substrate_types::fnv::hash64(&s.title),
            (s.start_date * 1000.0) as i64 as u64,
            substrate_types::fnv::hash64(&s.calendar_identifier),
            att_hash,
        ];
        let fp = simhash::fingerprint_from_subhashes(&subhashes, self.hyperplanes);
        AmbientSampleRow {
            row_id, capture_hlc: hlc,
            stream_source: StreamSourceFlag::EventKit as u8,
            fingerprint: fp,
            lattice_udc: "65.012.4".to_string(),
            payload: Vec::new(),
        }
    }
}
