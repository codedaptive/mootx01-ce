//! The JSON encoding of a `TypedValue::Array`, stored as a BLOB.

use super::*;

/// Serialize a `TypedValue` array into a JSON byte vector.
///
/// Each element becomes `{"type":"<type_description>","value":"<string_form>"}`.
/// The resulting bytes are stored as a BLOB.
///
/// `ColumnType` has no `Array` variant, so arrays are written as a BLOB and read
/// back as `Blob`: `read_column` has no array branch and returns `.blob` for an
/// untyped BLOB column. No serde_json dependency: every TypedValue is
/// representable as a flat string.
pub(super) fn typed_value_array_to_json(values: &[TypedValue]) -> Vec<u8> {
    let mut out = String::from("[");
    for (i, v) in values.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let (type_str, value_str) = typed_value_to_json_pair(v);
        // Escape double-quotes inside the value string to keep JSON valid.
        let escaped = value_str.replace('\\', "\\\\").replace('"', "\\\"");
        out.push_str(&format!(r#"{{"type":"{}","value":"{}"}}"#, type_str, escaped));
    }
    out.push(']');
    out.into_bytes()
}

/// Return the (type, value) string pair for one TypedValue
/// (PERSISTENCEKIT_SPEC § value-codec).
fn typed_value_to_json_pair(v: &TypedValue) -> (&'static str, String) {
    match v {
        TypedValue::Null => ("null", String::new()),
        TypedValue::Bool(b) => ("bool", if *b { "true" } else { "false" }.to_string()),
        TypedValue::Int(i) => ("int", i.to_string()),
        TypedValue::Bitmap(i) => ("bitmap", i.to_string()),
        TypedValue::Float(f) => ("float", f.to_string()),
        TypedValue::Text(s) => ("text", s.clone()),
        TypedValue::Blob(b) => ("blob", base64_encode(b)),
        TypedValue::Uuid(u) => ("uuid", u.to_string().to_uppercase()),
        TypedValue::Timestamp(ms) => ("timestamp", format_iso8601(*ms)),
        TypedValue::Json(b) => ("json", String::from_utf8_lossy(b).into_owned()),
        TypedValue::Hlc(h) => ("hlc", h.packed().to_string()),
        TypedValue::Fingerprint(fp) => (
            "fingerprint",
            format!("{}:{}:{}:{}", fp.block0, fp.block1, fp.block2, fp.block3),
        ),
        TypedValue::Array(_) => ("array", "[nested]".to_string()),
    }
}
