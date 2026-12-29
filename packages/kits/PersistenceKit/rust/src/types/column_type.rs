//! `ColumnType`: a column's storage type.

/// Column storage type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ColumnType {
    Uuid,
    Bitmap,
    Text,
    Timestamp,
    Float,
    Int,
    Bool,
    Blob,
    Json,
    Hlc,
    Fingerprint,
}
