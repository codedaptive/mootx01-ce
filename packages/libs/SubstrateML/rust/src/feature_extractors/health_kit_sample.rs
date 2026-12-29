// feature_extractors/health_kit_sample.rs
//
// `HealthKitSample`.

// MARK: - HealthKit

#[derive(Debug, Clone)]
pub struct HealthKitSample {
    pub quantity_type: String,
    pub value: f64,
    pub unit: String,
    pub start_date: f64,
    pub end_date: f64,
    pub source_device: String,
}
