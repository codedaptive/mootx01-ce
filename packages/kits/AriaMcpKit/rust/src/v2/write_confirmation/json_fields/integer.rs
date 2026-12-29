use serde_json::{Map, Value};

/// The integer at `key`, or 0 when it is absent or not a whole number. A whole
/// double counts, as Swift's `JSONValue.integerValue` reads it.
pub(in crate::v2::write_confirmation) fn integer(object: &Map<String, Value>, key: &str) -> i64 {
    let Some(value) = object.get(key) else { return 0 };
    value.as_i64().unwrap_or_else(|| match value.as_f64() {
        Some(whole) if whole.fract() == 0.0 && whole >= i64::MIN as f64 && whole < i64::MAX as f64 => whole as i64,
        _ => 0,
    })
}
