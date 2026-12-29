// feature_extractors/core_location_sample.rs
//
// `CoreLocationSample`.

// MARK: - CoreLocation

#[derive(Debug, Clone, Copy)]
pub struct CoreLocationSample {
    pub latitude: f64,
    pub longitude: f64,
    pub altitude: f64,
    pub speed: f64,
    pub course: f64,
    pub timestamp: f64,
    pub horizontal_accuracy: f64,
}
