use persistence_kit::timestamp::parse_iso8601;
use persistence_kit::types::{StorageRow, TypedValue};
use uuid::Uuid;

use super::InventorySnapshotDecodeError;

pub(super) fn required_text(table: &'static str, column: &'static str, row: &StorageRow) -> Result<String, InventorySnapshotDecodeError> {
    match row.get(column) {
        Some(TypedValue::Text(value)) => Ok(value.clone()),
        Some(value) => invalid(table, column, format!("expected text, got {}", value.type_description())),
        None => Err(InventorySnapshotDecodeError::MissingColumn { table, column }),
    }
}

pub(super) fn required_uuid(table: &'static str, column: &'static str, row: &StorageRow) -> Result<Uuid, InventorySnapshotDecodeError> {
    let text = required_text(table, column, row)?;
    Uuid::parse_str(&text).map_err(|_| InventorySnapshotDecodeError::InvalidValue {
        table,
        column,
        detail: "expected UUID text".to_string(),
    })
}

/// Absent or Null is `None`; Timestamp or Int is its value; ISO8601 text is its epoch ms, any other text `None`; other kinds are invalid.
pub(super) fn optional_timestamp(table: &'static str, column: &'static str, row: &StorageRow) -> Result<Option<i64>, InventorySnapshotDecodeError> {
    match row.get(column) {
        None | Some(TypedValue::Null) => Ok(None),
        Some(TypedValue::Timestamp(value)) | Some(TypedValue::Int(value)) => Ok(Some(*value)),
        Some(TypedValue::Text(text)) => Ok(parse_iso8601(text)),
        Some(value) => invalid(table, column, format!("expected timestamp or null, got {}", value.type_description())),
    }
}

pub(super) fn sensitivity_raw(bitmap: i64) -> i64 {
    (bitmap >> 6) & 0x3f
}

pub(super) fn invalid<T>(
    table: &'static str,
    column: &'static str,
    detail: impl Into<String>,
) -> Result<T, InventorySnapshotDecodeError> {
    Err(InventorySnapshotDecodeError::InvalidValue { table, column, detail: detail.into() })
}
