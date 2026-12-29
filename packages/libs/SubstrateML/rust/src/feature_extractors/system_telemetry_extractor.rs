// feature_extractors/system_telemetry_extractor.rs
//
// `SystemTelemetryExtractor`.

use substrate_types::hyperplane::HyperplaneFamily;

pub struct SystemTelemetryExtractor<'a> {
    pub hyperplanes: &'a [HyperplaneFamily; 4],
}
