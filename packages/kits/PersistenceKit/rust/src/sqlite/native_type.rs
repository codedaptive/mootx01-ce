//! The SQLite storage class of each column type.

use super::*;

pub(super) fn native_type(t: ColumnType) -> &'static str {
    match t {
        ColumnType::Uuid | ColumnType::Text | ColumnType::Timestamp => "TEXT",
        ColumnType::Bitmap | ColumnType::Int | ColumnType::Bool | ColumnType::Hlc => "INTEGER",
        ColumnType::Float => "REAL",
        ColumnType::Blob | ColumnType::Json | ColumnType::Fingerprint => "BLOB",
    }
}
