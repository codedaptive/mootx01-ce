use persistence_kit::types::{StorageRow, TypedValue};
use uuid::Uuid;

use crate::node::Node;

use super::helpers::{invalid, optional_timestamp, required_text, required_uuid};
use super::{InventorySnapshotDecodeError, InventorySnapshotNode};

const NODES: &str = "nodes";

/// Decode one node row without the permissive empty-string/zero fallbacks.
pub fn decode_node_row(
    row: &StorageRow,
) -> Result<InventorySnapshotNode, InventorySnapshotDecodeError> {
    let id = required_uuid(NODES, "id", row)?;
    let parent_id = optional_uuid(NODES, "parent_id", row)?;
    let display_name = required_text(NODES, "display_name", row)?;
    if display_name.trim().is_empty() {
        return invalid(NODES, "display_name", "must not be blank");
    }
    let lookup_name = required_text(NODES, "lookup_name", row)?;
    if lookup_name != Node::normalize_lookup_name(&display_name) {
        return invalid(NODES, "lookup_name", "does not normalize from display_name");
    }
    let depth = required_i32(NODES, "depth", row)?;
    // 0 estate, 1 wing, 2 room, 3 chest (ADR-026, spec § 12).
    if !(0..=crate::node_store::NodeStore::CHEST_DEPTH).contains(&depth) {
        return invalid(NODES, "depth", "must be 0, 1, 2, or 3");
    }
    let lifecycle = required_i32(NODES, "lifecycle", row)?;
    if !matches!(lifecycle, 0 | 1) {
        return invalid(NODES, "lifecycle", "must be active (0) or tombstoned (1)");
    }
    let tombstoned_at = optional_timestamp(NODES, "tombstoned_at", row)?;
    let tombstoned_hlc = optional_hlc(NODES, "tombstoned_hlc", row)?;
    match (lifecycle, tombstoned_at, tombstoned_hlc) {
        (0, None, None) | (1, Some(_), Some(_)) => {}
        (0, _, _) => return invalid(NODES, "lifecycle", "active node has tombstone metadata"),
        (1, _, _) => return invalid(NODES, "lifecycle", "tombstoned node lacks tombstone metadata"),
        _ => unreachable!("lifecycle is constrained above"),
    }
    Ok(InventorySnapshotNode {
        id,
        parent_id,
        display_name,
        lookup_name,
        depth,
        lifecycle,
        tombstoned_at,
    })
}

fn optional_uuid(table: &'static str, column: &'static str, row: &StorageRow) -> Result<Option<Uuid>, InventorySnapshotDecodeError> {
    match row.get(column) {
        None | Some(TypedValue::Null) => Ok(None),
        Some(TypedValue::Text(value)) => Uuid::parse_str(value).map(Some).map_err(|_| {
            InventorySnapshotDecodeError::InvalidValue { table, column, detail: "expected UUID text or null".to_string() }
        }),
        Some(value) => invalid(table, column, format!("expected UUID text or null, got {}", value.type_description())),
    }
}

fn required_i32(table: &'static str, column: &'static str, row: &StorageRow) -> Result<i32, InventorySnapshotDecodeError> {
    match row.get(column) {
        Some(TypedValue::Int(value)) => i32::try_from(*value).map_err(|_| InventorySnapshotDecodeError::InvalidValue {
            table, column, detail: "outside i32 range".to_string(),
        }),
        Some(value) => invalid(table, column, format!("expected int, got {}", value.type_description())),
        None => Err(InventorySnapshotDecodeError::MissingColumn { table, column }),
    }
}

fn optional_hlc(table: &'static str, column: &'static str, row: &StorageRow) -> Result<Option<()>, InventorySnapshotDecodeError> {
    match row.get(column) {
        None | Some(TypedValue::Null) => Ok(None),
        Some(TypedValue::Hlc(_)) | Some(TypedValue::Int(_)) => Ok(Some(())),
        Some(value) => invalid(table, column, format!("expected HLC or null, got {}", value.type_description())),
    }
}
