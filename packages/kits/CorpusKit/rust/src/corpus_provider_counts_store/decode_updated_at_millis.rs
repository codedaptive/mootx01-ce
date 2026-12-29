// decode_updated_at_millis.rs: the `updated_at` decoder shared by the counts and reference row decoders.

use persistence_kit::TypedValue;

/// Decode `updated_at` to epoch milliseconds, tolerant of `Timestamp(i64)` (already
/// milliseconds) and `Text` ISO8601 — the same SQLite re-parse caveat as
/// `basis_store::decode_trained_at_secs`. The text form is read through the
/// persistence codec first, which keeps the millisecond fraction the SQLite backend
/// writes. Text outside that codec's accept set (for example a zone-less
/// `YYYY-MM-DDTHH:MM:SS`) falls back to the basis store's inline whole-second parser.
pub(super) fn decode_updated_at_millis(value: Option<&TypedValue>) -> Option<i64> {
    match value {
        Some(TypedValue::Timestamp(millis)) => Some(*millis),
        Some(TypedValue::Text(s)) => persistence_kit::timestamp::parse_iso8601(s)
            .or_else(|| crate::basis_store::parse_iso8601_utc(s).map(|secs| secs * 1000)),
        _ => None,
    }
}
