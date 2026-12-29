// feature_extractors/event_kit_sample.rs
//
// `EventKitSample`.

// MARK: - EventKit

#[derive(Debug, Clone)]
pub struct EventKitSample {
    pub event_identifier: String,
    pub title: String,
    pub start_date: f64,
    pub end_date: f64,
    pub calendar_identifier: String,
    pub attendees: Vec<String>,
    pub location: String,
}
