//! `iso8601_to_epoch`: ISO-8601 UTC TEXT back to epoch seconds.

use chrono::{DateTime, Utc};

/// Decode an ISO-8601 UTC TEXT timestamp back to epoch seconds (f64).
/// Returns 0.0 on parse failure.
pub(crate) fn iso8601_to_epoch(s: &str) -> f64 {
    // Try RFC-3339 parse (superset of ISO-8601 with trailing 'Z').
    s.parse::<DateTime<Utc>>()
        .map(|dt| dt.timestamp() as f64 + dt.timestamp_subsec_millis() as f64 / 1000.0)
        .unwrap_or(0.0)
}
