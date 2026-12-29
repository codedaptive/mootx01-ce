use persistence_kit::types::TypedValue;

/// Serialise a TypedValue to the Swift-authority CSV spelling.
/// Opaque values and null are empty; timestamps are whole-second UTC and
/// floats retain .0 and Swift exponent spelling. CSV escaping is separate.
pub(super) fn typed_value_to_csv_text(v: &TypedValue) -> String {
    match v {
        TypedValue::Null => String::new(),
        TypedValue::Bool(b) => if *b { "true" } else { "false" }.to_string(),
        TypedValue::Int(i) => format!("{}", i),
        TypedValue::Bitmap(i) => format!("{}", i),
        TypedValue::Float(d) => crate::result_composer::format_float(*d),
        TypedValue::Text(s) => s.clone(),
        TypedValue::Uuid(u) => u.to_string(),
        // BUG: for -62135596800000 ms Swift's Foundation formatter prints
        // `0001-01-03T00:00:00Z` while this prints `0001-01-01T00:00:00Z` (calendar
        // difference; the cause is not yet ruled).
        TypedValue::Timestamp(ms) => crate::result_composer::iso8601_utc(ms.div_euclid(1000)),
        TypedValue::Blob(_) | TypedValue::Json(_) | TypedValue::Hlc(_)
            | TypedValue::Fingerprint(_) | TypedValue::Array(_) => String::new(),
    }
}
