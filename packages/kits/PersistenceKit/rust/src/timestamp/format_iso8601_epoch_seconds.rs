//! The epoch-seconds writer: formats an `f64` count of seconds since
//! 1970-01-01 as the canonical millisecond text, byte for byte what Swift
//! writes for a `Date` built from the same seconds.

use super::format_iso8601;

/// Format `secs` (binary64 seconds since 1970-01-01T00:00:00Z) as canonical
/// ISO-8601 UTC text, `YYYY-MM-DDTHH:MM:SS.fffZ`: exactly the text Swift's
/// `ISO8601.string(from: Date(timeIntervalSince1970: secs))` writes.
///
/// Rounding: the seconds pass through Swift `Date`'s reference-date storage
/// (subtract 978 307 200, add it back), are scaled to milliseconds, and are
/// rounded half up (`floor(ms + 0.5)`).
/// NaN writes the epoch, 1970-01-01T00:00:00.000Z, with a warning on stderr.
/// ±infinity and instants outside 0001..9999 write the clamp bounds of
/// [`format_iso8601`], with its warning.
/// The shared fixture `Tests/Conformance/timestamp_epoch_seconds.tsv` pins
/// both ports to the same bytes.
pub fn format_iso8601_epoch_seconds(secs: f64) -> String {
    // Swift's `Date` stores seconds since 2001-01-01; the round trip through
    // that offset can change the double, and parity keeps it.
    // rustc never reassociates plain f64 ops, so the subtract and add both run.
    let raw = ((secs - 978_307_200.0) + 978_307_200.0) * 1000.0 + 0.5;
    if raw.is_nan() {
        eprintln!(
            "[persistence_kit] WARNING: timestamp is NaN; writing the epoch \
             (1970-01-01T00:00:00.000Z). Investigate the upstream source of this value."
        );
        return format_iso8601(0);
    }
    // Saturating cast; floor(raw) < MIN iff raw < MIN, > MAX iff raw >= MAX + 1: Swift's clamp.
    format_iso8601(raw.floor() as i64)
}
