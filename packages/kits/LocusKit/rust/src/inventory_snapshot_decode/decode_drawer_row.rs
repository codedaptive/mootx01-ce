use persistence_kit::timestamp::parse_iso8601;
use persistence_kit::types::{StorageRow, TypedValue};

use super::helpers::{invalid, optional_timestamp, required_text, required_uuid, sensitivity_raw};
use super::{InventorySnapshotDecodeError, InventorySnapshotDrawer};

const DRAWERS: &str = "drawers";

/// Decode one drawer row without the permissive legacy scan fallbacks.
pub fn decode_drawer_row(
    row: &StorageRow,
) -> Result<InventorySnapshotDrawer, InventorySnapshotDecodeError> {
    let id = required_text(DRAWERS, "id", row)?;
    if id.is_empty() {
        return invalid(DRAWERS, "id", "must not be empty");
    }
    // The unset sentinel (empty text) decodes to `deterministic_row_key(id)`, the key
    // `drawer_from_row` also uses, so every snapshot of the row reports one lineage
    // (LOCUSKIT_SPEC, Unset lineage on decode). `id` is checked non-empty above.
    // Any other text must be a UUID.
    let lineage_id = if required_text(DRAWERS, "lineageID", row)?.is_empty() {
        persistence_kit::row_key_derivation::deterministic_row_key(&id)
    } else {
        required_uuid(DRAWERS, "lineageID", row)?
    };
    let parent_node_id = required_uuid(DRAWERS, "parent_node_id", row)?;
    let filed_at = required_timestamp(DRAWERS, "filedAt", row)?;
    let event_time = required_timestamp(DRAWERS, "eventTime", row)?;
    let tombstoned_at = optional_timestamp(DRAWERS, "tombstonedAt", row)?;
    let provenance = required_bitmap(DRAWERS, "provenance", row)?;
    let adjective_bitmap = required_bitmap(DRAWERS, "adjectiveBitmap", row)?;
    validate_adjective_bitmap(adjective_bitmap)?;
    let subject = optional_text(DRAWERS, "subject", row)?;
    Ok(InventorySnapshotDrawer {
        id,
        lineage_id,
        parent_node_id,
        filed_at,
        event_time,
        tombstoned_at,
        provenance,
        adjective_bitmap,
        subject,
    })
}

fn optional_text(table: &'static str, column: &'static str, row: &StorageRow) -> Result<Option<String>, InventorySnapshotDecodeError> {
    match row.get(column) {
        None | Some(TypedValue::Null) => Ok(None),
        Some(TypedValue::Text(value)) => Ok(Some(value.clone())),
        Some(value) => invalid(table, column, format!("expected text or null, got {}", value.type_description())),
    }
}

/// Timestamp or Int is its value; ISO8601 text is its epoch ms; an absent column is missing; other text, Null and other kinds are invalid.
fn required_timestamp(table: &'static str, column: &'static str, row: &StorageRow) -> Result<i64, InventorySnapshotDecodeError> {
    match row.get(column) {
        Some(TypedValue::Timestamp(value)) | Some(TypedValue::Int(value)) => Ok(*value),
        Some(TypedValue::Text(text)) => match parse_iso8601(text) {
            Some(ms) => Ok(ms),
            None => invalid(table, column, "expected ISO8601 timestamp text"),
        },
        Some(value) => invalid(table, column, format!("expected timestamp, got {}", value.type_description())),
        None => Err(InventorySnapshotDecodeError::MissingColumn { table, column }),
    }
}

fn required_bitmap(table: &'static str, column: &'static str, row: &StorageRow) -> Result<i64, InventorySnapshotDecodeError> {
    match row.get(column) {
        Some(TypedValue::Bitmap(value)) | Some(TypedValue::Int(value)) => Ok(*value),
        Some(value) => invalid(table, column, format!("expected bitmap, got {}", value.type_description())),
        None => Err(InventorySnapshotDecodeError::MissingColumn { table, column }),
    }
}

fn validate_adjective_bitmap(bitmap: i64) -> Result<(), InventorySnapshotDecodeError> {
    let state = bitmap & 0x3f;
    if !matches!(state, 0 | 1 | 2 | 3 | 16 | 17 | 18 | 19 | 32 | 33) {
        return invalid(DRAWERS, "adjectiveBitmap", "has reserved state field");
    }
    if !matches!(sensitivity_raw(bitmap), 0 | 16 | 32 | 48) {
        return invalid(DRAWERS, "adjectiveBitmap", "has reserved sensitivity field");
    }
    Ok(())
}
