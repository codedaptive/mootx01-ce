// feature_extractors/screen_time_sample.rs
//
// `ScreenTimeSample`.

// MARK: - ScreenTime

#[derive(Debug, Clone)]
pub struct ScreenTimeSample {
    pub app_bundle_id: String,
    pub category_identifier: String,
    pub usage_seconds: i64,
    pub pickups: i64,
    pub notifications: i64,
    pub window_start: f64,
    pub window_end: f64,
}
