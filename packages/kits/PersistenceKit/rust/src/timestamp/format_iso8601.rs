//! format_iso8601: an epoch-millisecond instant as canonical millisecond ISO-8601 text.

use super::clamp_round_trip_ms;

/// Format an epoch-millisecond instant as canonical ISO-8601 UTC text,
/// `YYYY-MM-DDTHH:MM:SS.fffZ` (always three fraction digits), proleptic
/// Gregorian.
///
/// The value is first clamped by [`clamp_round_trip_ms`] to
/// 0001-01-01T00:00:00.000Z .. 9999-12-31T23:59:59.999Z, the rule the
/// PostgreSQL writer applies too, so every text this writes reads back through
/// [`parse_iso8601`](super::parse_iso8601). Within the clamp `from_timestamp_millis` always
/// succeeds; the empty-string fallback only keeps the function total.
pub fn format_iso8601(ms: i64) -> String {
    let clamped = clamp_round_trip_ms(ms);
    chrono::DateTime::from_timestamp_millis(clamped)
        .map(|dt| dt.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string())
        .unwrap_or_default()
}
