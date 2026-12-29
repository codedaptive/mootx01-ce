//! opt_stored_date_ms: an optional stored date cell to epoch milliseconds.
use super::*;

/// The epoch milliseconds of an optional date column; text is read through the one ISO8601 accept set.
pub(super) fn opt_stored_date_ms(v: Option<&TypedValue>) -> Option<i64> {
    match v {
        Some(TypedValue::Text(s)) => persistence_kit::timestamp::parse_iso8601(s),
        other => opt_int_value_of(other),
    }
}
