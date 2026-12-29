//! `typed_value_to_json`: one dataset cell as a JSON value, opaque contents withheld.

use serving_lib::JsonValue;

use persistence_kit::types::TypedValue;

/// Project dataset cells without disclosing opaque contents: blob, JSON, HLC,
/// fingerprint and array cells show their type only.
/// Floats remain JSON numbers; only CSV/S6 use the presentation formatter.
pub(super) fn typed_value_to_json(value: &TypedValue) -> JsonValue {
    match value {
        TypedValue::Null => JsonValue::Null,
        TypedValue::Bool(value) => JsonValue::Bool(*value),
        TypedValue::Int(value) | TypedValue::Bitmap(value) => JsonValue::Integer(*value),
        TypedValue::Float(value) => JsonValue::Double(*value),
        TypedValue::Text(value) => JsonValue::String(value.clone()),
        TypedValue::Uuid(value) => JsonValue::String(value.hyphenated().to_string()),
        // BUG K-159: for -62135596800000 ms Swift's Foundation formatter prints
        // `0001-01-03T00:00:00Z` while this prints `0001-01-01T00:00:00Z` (calendar
        // difference; the cause is not yet ruled).
        TypedValue::Timestamp(ms) => JsonValue::String(crate::result_composer::iso8601_utc(ms.div_euclid(1000))),
        TypedValue::Blob(_) => JsonValue::String("<blob>".to_owned()),
        TypedValue::Json(_) => JsonValue::String("<json>".to_owned()),
        TypedValue::Hlc(_) => JsonValue::String("<hlc>".to_owned()),
        TypedValue::Fingerprint(_) => JsonValue::String("<fingerprint>".to_owned()),
        TypedValue::Array(_) => JsonValue::String("<array>".to_owned()),
    }
}
