// feature_extractors.rs
//
// Per-stream feature extractors per cookbook § 3.9.
//
// Five streams: HealthKit, CoreLocation, EventKit, ScreenTime,
// SystemTelemetry. OS-bound capture lives in ARIA_iOS/ARIA_MacOS;
// only the substrate-side encoding (subhash composition,
// SimHash, lattice anchor selection) lives here.

mod ambient_sample_row;
mod core_location_extractor;
mod core_location_extractor_impl;
mod core_location_sample;
mod encode_payload;
mod event_kit_extractor;
mod event_kit_extractor_impl;
mod event_kit_sample;
mod health_kit_extractor;
mod health_kit_extractor_impl;
mod health_kit_sample;
mod quantize_geohash;
mod screen_time_extractor;
mod screen_time_extractor_impl;
mod screen_time_sample;
mod stream_source_flag;
mod system_telemetry_extractor;
mod system_telemetry_extractor_impl;
mod system_telemetry_sample;

pub use ambient_sample_row::AmbientSampleRow;
pub use core_location_extractor::CoreLocationExtractor;
pub use core_location_sample::CoreLocationSample;
pub use encode_payload::encode_payload;
pub use event_kit_extractor::EventKitExtractor;
pub use event_kit_sample::EventKitSample;
pub use health_kit_extractor::HealthKitExtractor;
pub use health_kit_sample::HealthKitSample;
pub use screen_time_extractor::ScreenTimeExtractor;
pub use screen_time_sample::ScreenTimeSample;
pub use stream_source_flag::StreamSourceFlag;
pub use system_telemetry_extractor::SystemTelemetryExtractor;
pub use system_telemetry_sample::SystemTelemetrySample;

#[cfg(test)]
use substrate_types::hlc::HLC;
#[cfg(test)]
use substrate_types::hyperplane::HyperplaneFamily;
#[cfg(test)]
use quantize_geohash::quantize_geohash;

#[cfg(test)]
mod tests {
    use super::*;

    fn family() -> [HyperplaneFamily; 4] {
        std::array::from_fn(|i| HyperplaneFamily::generate(&[0x5A; 32], i, 64, 1.0))
    }
    fn hlc(t: i64) -> HLC { HLC::new(t, 0, 1) }
    fn health_sample(value: f64) -> HealthKitSample {
        HealthKitSample { quantity_type: "stepCount".into(), value, unit: "count".into(), start_date: 1000.0, end_date: 2000.0, source_device: "Watch".into() }
    }

    #[test]
    fn health_kit_deterministic() {
        let family = family();
        let ex = HealthKitExtractor { hyperplanes: &family };
        let a = ex.extract(&health_sample(1234.0), hlc(100), 1);
        let b = ex.extract(&health_sample(1234.0), hlc(100), 1);
        assert_eq!(a.fingerprint, b.fingerprint);
        assert_eq!(a.payload, b.payload);
    }

    #[test]
    fn stream_source_and_lattice() {
        let family = family();
        let health = HealthKitExtractor { hyperplanes: &family }.extract(&health_sample(1234.0), hlc(1), 1);
        assert_eq!(health.stream_source, StreamSourceFlag::HealthKit as u8);
        assert_eq!(health.lattice_udc, "613.71");
        let loc = CoreLocationExtractor { hyperplanes: &family }.extract(&CoreLocationSample { latitude: 37.33, longitude: -122.03, altitude: 10.0, speed: 1.0, course: 90.0, timestamp: 1.0, horizontal_accuracy: 5.0 }, hlc(1), 1);
        assert_eq!(loc.stream_source, StreamSourceFlag::CoreLocation as u8);
        assert_eq!(loc.lattice_udc, "914");
        assert!(loc.payload.is_empty());
    }

    #[test]
    fn passes_through_identity() {
        let family = family();
        let row = HealthKitExtractor { hyperplanes: &family }.extract(&health_sample(1234.0), hlc(777), 1);
        assert_eq!(row.row_id, 1);
        assert_eq!(row.capture_hlc, hlc(777));
    }

    #[test]
    fn sensitivity() {
        let family = family();
        let ex = HealthKitExtractor { hyperplanes: &family };
        let a = ex.extract(&health_sample(100.0), hlc(1), 1);
        let b = ex.extract(&health_sample(999_999.0), hlc(1), 1);
        assert_ne!(a.fingerprint, b.fingerprint);
    }

    #[test]
    fn event_kit_attendee_order_independent() {
        let family = family();
        let ex = EventKitExtractor { hyperplanes: &family };
        let sample = |attendees: Vec<String>| EventKitSample { event_identifier: "E1".into(), title: "Standup".into(), start_date: 1000.0, end_date: 2000.0, calendar_identifier: "work".into(), attendees, location: "Room 1".into() };
        let ab = ex.extract(&sample(vec!["alice".into(), "bob".into()]), hlc(1), 1);
        let ba = ex.extract(&sample(vec!["bob".into(), "alice".into()]), hlc(1), 1);
        assert_eq!(ab.fingerprint, ba.fingerprint);
    }

    #[test]
    fn geohash_quantization() {
        let g1 = quantize_geohash(37.331, -122.031, 2);
        let g2 = quantize_geohash(37.331, -122.031, 2);
        assert_eq!(g1, g2);
        assert_eq!(g1, "3733,-12204");
    }
}
