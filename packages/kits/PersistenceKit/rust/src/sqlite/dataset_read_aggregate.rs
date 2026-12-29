//! Read one dataset aggregate value.

use super::*;

/// Read a MIN/MAX aggregate value from a rusqlite Row at `index`.
/// No type hint → SQLite affinity drives TypedValue case.
/// REAL → TypedValue::Float(f64) — f64 only, satisfying the cross-leg wire rule.
pub(super) fn dataset_read_aggregate(
    row: &rusqlite::Row,
    index: usize,
) -> rusqlite::Result<TypedValue> {
    use rusqlite::types::ValueRef;
    Ok(match row.get_ref(index)? {
        ValueRef::Null => TypedValue::Null,
        ValueRef::Integer(i) => TypedValue::Int(i),
        ValueRef::Real(f) => TypedValue::Float(f),  // f64 — never f32
        ValueRef::Text(b) => TypedValue::Text(
            std::str::from_utf8(b).unwrap_or("").to_string(),
        ),
        ValueRef::Blob(b) => TypedValue::Blob(b.to_vec()),
    })
}
