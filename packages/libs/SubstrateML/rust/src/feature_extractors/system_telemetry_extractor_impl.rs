// feature_extractors/system_telemetry_extractor_impl.rs
//
// Inherent impl of `SystemTelemetryExtractor`.

use substrate_types::simhash;
use substrate_types::hlc::HLC;

use super::{AmbientSampleRow, StreamSourceFlag, SystemTelemetryExtractor, SystemTelemetrySample};

impl<'a> SystemTelemetryExtractor<'a> {
    pub fn extract(&self, s: &SystemTelemetrySample, hlc: HLC, row_id: u128) -> AmbientSampleRow {
        let subhashes = [
            ((s.cpu_percent * 100.0) as u64).wrapping_mul(0x100000001B3),
            s.memory_used_bytes,
            s.network_up_bytes.wrapping_add(s.network_down_bytes),
            (s.thermal_state as u64).wrapping_mul(0x10000)
                .wrapping_add((s.battery_level * 1000.0) as u64),
        ];
        let fp = simhash::fingerprint_from_subhashes(&subhashes, self.hyperplanes);
        AmbientSampleRow {
            row_id, capture_hlc: hlc,
            stream_source: StreamSourceFlag::SystemTelemetry as u8,
            fingerprint: fp,
            lattice_udc: "004.2".to_string(),
            payload: Vec::new(),
        }
    }
}
