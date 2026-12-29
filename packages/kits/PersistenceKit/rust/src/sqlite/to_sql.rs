//! A `TypedValue` as the SQLite value it binds as.

use super::*;

pub(super) fn to_sql(value: &TypedValue) -> SqlValue {
    match value {
        TypedValue::Null => SqlValue::Null,
        TypedValue::Bool(b) => SqlValue::Integer(if *b { 1 } else { 0 }),
        TypedValue::Int(i) => SqlValue::Integer(*i),
        TypedValue::Bitmap(i) => SqlValue::Integer(*i),
        TypedValue::Float(f) => SqlValue::Real(*f),
        TypedValue::Text(s) => SqlValue::Text(s.clone()),
        TypedValue::Blob(b) => SqlValue::Blob(b.clone()),
        TypedValue::Json(b) => SqlValue::Blob(b.clone()),
        TypedValue::Uuid(u) => SqlValue::Text(u.to_string().to_uppercase()),
        TypedValue::Timestamp(ms) => SqlValue::Text(format_iso8601(*ms)),
        TypedValue::Hlc(h) => SqlValue::Integer(h.packed() as i64),
        TypedValue::Fingerprint(fp) => {
            // Store as 32-byte little-endian wire encoding (Fingerprint256::wire_bytes).
            // Blocks are written block0 first, each in little-endian byte order.
            // Fingerprint256::from_wire_bytes decodes this format on the read side.
            // Byte order only has to round-trip within this port.
            SqlValue::Blob(fp.wire_bytes().to_vec())
        }
        TypedValue::Array(values) => {
            // Serialize as a JSON array of {type, value} objects.
            SqlValue::Blob(typed_value_array_to_json(values))
        }
    }
}
