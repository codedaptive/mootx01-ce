use std::hint::black_box;
use std::time::Duration;

use harness::SplitMix64;
use substrate_ml::feature_extractors::{
    CoreLocationExtractor, CoreLocationSample, HealthKitExtractor, HealthKitSample,
};
use substrate_types::hlc::HLC;
use substrate_types::hyperplane::HyperplaneFamily;

use super::make::make;
use super::measurement::Measurement;
use super::time_loop::time_loop;

pub(crate) fn measure_feature_extractors(
    _rng: &mut SplitMix64,
    warmup: Duration,
    measure: Duration,
) -> Vec<Measurement> {
    let mut out = Vec::new();
    let family = HyperplaneFamily::generate(&[0u8; 32], 0, 64, 0.5);
    let family1 = HyperplaneFamily::generate(&[0u8; 32], 1, 64, 0.5);
    let family2 = HyperplaneFamily::generate(&[0u8; 32], 2, 64, 0.5);
    let family3 = HyperplaneFamily::generate(&[0u8; 32], 3, 64, 0.5);
    let hyperplanes = [family, family1, family2, family3];
    let hlc = HLC {
        physical_time: 1_700_000_000_000,
        logical_count: 0,
        node_id: 1,
    };
    let extractor = HealthKitExtractor {
        hyperplanes: &hyperplanes,
    };
    let sample = HealthKitSample {
        quantity_type: "stepCount".into(),
        value: 8500.0,
        unit: "count".into(),
        start_date: 1_700_000_000.0,
        end_date: 1_700_003_600.0,
        source_device: "iPhone".into(),
    };
    let t = time_loop(warmup, measure, || {
        black_box(extractor.extract(&sample, hlc, 0x12345678));
    });
    out.push(make(
        "feature_extractor_healthkit",
        "single_sample".into(),
        t,
    ));
    let ext2 = CoreLocationExtractor {
        hyperplanes: &hyperplanes,
    };
    let cls = CoreLocationSample {
        latitude: 37.7749,
        longitude: -122.4194,
        altitude: 16.0,
        speed: 0.0,
        course: 0.0,
        timestamp: 1_700_000_000.0,
        horizontal_accuracy: 5.0,
    };
    let t = time_loop(warmup, measure, || {
        black_box(ext2.extract(&cls, hlc, 0x12345678));
    });
    out.push(make(
        "feature_extractor_corelocation",
        "single_sample".into(),
        t,
    ));
    out
}
