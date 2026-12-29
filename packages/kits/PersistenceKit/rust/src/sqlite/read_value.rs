//! One SQLite column value read back as the declared `TypedValue`.

use super::*;

/// Read a SQLite value back into a TypedValue, using the column's declared
/// ColumnType to disambiguate INTEGER (int/bitmap/bool/hlc) and TEXT
/// (text/uuid/timestamp).
///
/// **Type-tolerant vs. parse-failure distinction:**
/// - Type-tolerant decode of valid data in the wrong affinity is intentional
///   and stays: e.g. an INTEGER in a column with no declared type (`kit` is
///   `None`: a dataset column, or a physical column a full-row read carries
///   that the declaration does not name) falls through to `TypedValue::Int`.
///   This handles legitimate SQLite affinity coercions. A projected read of a
///   declared table never reaches this path for a column the declaration does
///   not name: it is refused before any SQL is built (S-190).
/// - Parse failure on a TEXT value for a .uuid or .timestamp column is a
///   data corruption signal: substituting `Uuid::nil()` or timestamp 0 would
///   create a silent identity lie. Return `Err(CorruptStoredValue)` instead.
pub(super) fn read_value(
    vref: ValueRef,
    kit: Option<ColumnType>,
    table: &str,
    column: &str,
) -> StorageResult<TypedValue> {
    match vref {
        ValueRef::Null => Ok(TypedValue::Null),
        ValueRef::Integer(i) => Ok(match kit {
            Some(ColumnType::Bitmap) => TypedValue::Bitmap(i),
            Some(ColumnType::Bool) => TypedValue::Bool(i != 0),
            Some(ColumnType::Hlc) => TypedValue::Hlc(unpack_hlc(i as u64)),
            _ => TypedValue::Int(i),
        }),
        ValueRef::Real(f) => Ok(TypedValue::Float(f)),
        ValueRef::Text(b) => {
            let s = str::from_utf8(b).unwrap_or("");
            match kit {
                Some(ColumnType::Uuid) => {
                    // A stored UUID string that cannot be parsed is corrupt data —
                    // substituting Uuid::nil() would silently mis-identify every
                    // downstream consumer of this row's identity field.
                    Uuid::parse_str(s).map(TypedValue::Uuid).map_err(|_| {
                        StorageError::CorruptStoredValue {
                            table: table.to_string(),
                            column: column.to_string(),
                            stored_text: s.to_string(),
                        }
                    })
                }
                Some(ColumnType::Timestamp) => {
                    // A stored timestamp string that cannot be parsed is corrupt
                    // data — substituting 0 (Unix epoch) would silently mis-date
                    // every temporal query over this row.
                    parse_iso8601(s)
                        .map(TypedValue::Timestamp)
                        .ok_or_else(|| StorageError::CorruptStoredValue {
                            table: table.to_string(),
                            column: column.to_string(),
                            stored_text: s.to_string(),
                        })
                }
                _ => Ok(TypedValue::Text(s.to_string())),
            }
        }
        ValueRef::Blob(b) => Ok(match kit {
            Some(ColumnType::Json) => TypedValue::Json(b.to_vec()),
            Some(ColumnType::Fingerprint) if b.len() == 32 => {
                // Decode the 32-byte little-endian wire encoding back to Fingerprint256.
                // Matches the wire_bytes() encoding written by `to_sql`.
                // A 32-byte BLOB on a fingerprint column that fails from_wire_bytes
                // is structurally impossible (wire_bytes always writes exactly 32 bytes
                // of valid data), so unwrap_or_else falls back to Blob to surface
                // the raw bytes rather than silently substituting a wrong fingerprint.
                use substrate_types::fingerprint256::Fingerprint256;
                Fingerprint256::from_wire_bytes(b)
                    .map(TypedValue::Fingerprint)
                    .unwrap_or_else(|_| TypedValue::Blob(b.to_vec()))
            }
            _ => TypedValue::Blob(b.to_vec()),
        }),
    }
}
