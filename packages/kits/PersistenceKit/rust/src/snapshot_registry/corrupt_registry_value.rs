//! corrupt_registry_value: the error for a snapshot registry column that
//! does not decode.

use super::SNAPSHOT_REGISTRY_TABLE;
use crate::error::StorageError;
use crate::types::TypedValue;

/// The `CorruptStoredValue` for a registry column that does not decode. Both
/// registry decodes use it: the HLC decode (`decode_registry_hlc`) and
/// `list_snapshots`' decode of `snapshot_id` and `created_at`. A caller with
/// an absent column passes `TypedValue::Null`, so absent reads "null", the
/// same as `Null`.
pub(super) fn corrupt_registry_value(column: &str, value: &TypedValue) -> StorageError {
    StorageError::CorruptStoredValue {
        table: SNAPSHOT_REGISTRY_TABLE.to_string(),
        column: column.to_string(),
        stored_text: stored_text(value),
    }
}

/// `stored_text` is the stored value as text: a text value verbatim, as the
/// SQLite reader reports it; an integer as its decimal digits, this
/// registry's own form; any other value its type name (`type_description`).
fn stored_text(value: &TypedValue) -> String {
    match value {
        TypedValue::Text(s) => s.clone(),
        TypedValue::Int(v) => v.to_string(),
        other => other.type_description().to_string(),
    }
}
