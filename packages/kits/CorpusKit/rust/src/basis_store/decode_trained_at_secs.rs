// decode_trained_at_secs.rs: `decode_trained_at_secs`, a part row's trained_at in either stored form.

use super::parse_iso8601_utc;
use persistence_kit::TypedValue;

/// Decode a basis row's trained_at field to Unix seconds, tolerant of BOTH
/// the semantic `Timestamp(i64)` form a migrate-aware connection returns AND
/// the `Text` ISO8601 form a fresh connection returns on read.
///
/// A migrate-aware connection populates its column-type registry from the
/// schema and re-parses TIMESTAMP columns to `Timestamp(i64)`. A SECOND
/// connection that merely opens the existing file returns the raw `Text`
/// ISO8601 form. Tolerating both forms prevents silently dropping every
/// persisted basis on reopen — the same resilience discipline that
/// `bundle_store::decode_chunk` uses.
pub(super) fn decode_trained_at_secs(value: Option<&TypedValue>) -> Option<i64> {
    match value {
        // `TypedValue::Timestamp` carries milliseconds (the SQLite backend renders it with
        // `iso8601(ms)`). The decoder divides by 1000, so the value is whole seconds, the unit
        // `parse_iso8601_utc` returns. Seconds must never be written into the millisecond slot.
        Some(TypedValue::Timestamp(millis)) => Some(*millis / 1000),
        Some(TypedValue::Text(s)) => parse_iso8601_utc(s),
        _ => None,
    }
}
