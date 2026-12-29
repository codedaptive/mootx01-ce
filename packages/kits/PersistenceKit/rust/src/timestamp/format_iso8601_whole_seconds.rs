//! format_iso8601_whole_seconds: an epoch-millisecond instant as whole-second ISO-8601 text.

use super::clamp_round_trip_ms;

/// Format an epoch-millisecond instant as whole-second ISO-8601 UTC text,
/// `YYYY-MM-DDTHH:MM:SSZ`, proleptic Gregorian: the value clamped by
/// [`clamp_round_trip_ms`], then floored to its second (euclidean, so
/// -1 ms is 1969-12-31T23:59:59Z). This is the codec's whole-second form. Its
/// Swift twin is `ISO8601.wholeSecondString(epochMilliseconds:)`, and the shared
/// fixture `Tests/Conformance/timestamp_whole_seconds.tsv` pins both ports to
/// the same bytes.
/// Recall-trace times and their window bounds are never in this form: they
/// use [`format_iso8601`](super::format_iso8601) (LOCUSKIT_SPEC I-7).
/// [`parse_iso8601`](super::parse_iso8601) reads it back to the floored instant.
pub fn format_iso8601_whole_seconds(ms: i64) -> String {
    let floored = clamp_round_trip_ms(ms).div_euclid(1000) * 1000;
    chrono::DateTime::from_timestamp_millis(floored)
        .map(|dt| dt.format("%Y-%m-%dT%H:%M:%SZ").to_string())
        .unwrap_or_default()
}
