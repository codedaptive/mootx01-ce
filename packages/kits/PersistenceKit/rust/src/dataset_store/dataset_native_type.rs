//! `dataset_native_type`: the SQLite native type of a dataset column.

use crate::types::ColumnType;

/// Map `ColumnType` to the SQLite native type string.
///
/// Mirrors `native_type` in `sqlite/native_type.rs`. Exported pub(crate) so the
/// `SqliteDatasetStoreShim` under `sqlite/` can use it without duplicating the mapping.
pub(crate) fn dataset_native_type(t: ColumnType) -> &'static str {
    match t {
        ColumnType::Uuid | ColumnType::Text | ColumnType::Timestamp => "TEXT",
        ColumnType::Bitmap | ColumnType::Int | ColumnType::Bool | ColumnType::Hlc => "INTEGER",
        ColumnType::Float => "REAL",
        ColumnType::Blob | ColumnType::Json | ColumnType::Fingerprint => "BLOB",
    }
}
