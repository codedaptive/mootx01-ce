use std::collections::{HashMap, HashSet};

use persistence_kit::types::StorageRow;
use uuid::Uuid;

use super::{decode_drawer_row, decode_node_row, InventorySnapshotDecodeError, InventorySnapshotEntry, InventorySnapshotNode};

/// Decode all supplied rows and prove every drawer sits under an active
/// room -> wing -> root chain. A corrupt or incomplete row rejects
/// the whole snapshot rather than producing a partial inventory.
pub fn decode_inventory_snapshot(
    drawer_rows: &[StorageRow],
    node_rows: &[StorageRow],
) -> Result<Vec<InventorySnapshotEntry>, InventorySnapshotDecodeError> {
    let nodes = decode_nodes(node_rows)?;
    let node_by_id = nodes
        .iter()
        .map(|node| (node.id, node))
        .collect::<HashMap<_, _>>();

    drawer_rows
        .iter()
        .map(|row| {
            let drawer = decode_drawer_row(row)?;
            // The parent is a room, or a chest under a room (ADR-026, spec
            // § 12). Chests are internal, so the proven chain is room, wing,
            // root either way.
            let room_id = match node_by_id.get(&drawer.parent_node_id) {
                Some(node) if node.depth == crate::node_store::NodeStore::CHEST_DEPTH => {
                    node.parent_id.ok_or_else(|| InventorySnapshotDecodeError::InvalidAncestry {
                        drawer_id: drawer.id.clone(),
                        detail: "chest has no room parent".to_string(),
                    })?
                }
                _ => drawer.parent_node_id,
            };
            let room = require_role(&node_by_id, room_id, 2, "room", &drawer.id)?;
            let wing_id = room.parent_id.ok_or_else(|| InventorySnapshotDecodeError::InvalidAncestry {
                drawer_id: drawer.id.clone(),
                detail: "room has no wing parent".to_string(),
            })?;
            let wing = require_role(&node_by_id, wing_id, 1, "wing", &drawer.id)?;
            let root_id = wing.parent_id.ok_or_else(|| InventorySnapshotDecodeError::InvalidAncestry {
                drawer_id: drawer.id.clone(),
                detail: "wing has no root parent".to_string(),
            })?;
            let root = require_role(&node_by_id, root_id, 0, "root", &drawer.id)?;
            if root.parent_id.is_some() {
                return Err(InventorySnapshotDecodeError::InvalidAncestry {
                    drawer_id: drawer.id.clone(),
                    detail: "root has a parent".to_string(),
                });
            }
            let chain = [room.id, wing.id, root.id];
            if chain.iter().copied().collect::<HashSet<_>>().len() != chain.len() {
                return Err(InventorySnapshotDecodeError::InvalidAncestry {
                    drawer_id: drawer.id.clone(),
                    detail: "containment cycle".to_string(),
                });
            }
            Ok(InventorySnapshotEntry {
                drawer,
                room: room.display_name.clone(),
                wing: wing.display_name.clone(),
                root: root.display_name.clone(),
            })
        })
        .collect()
}

fn decode_nodes(rows: &[StorageRow]) -> Result<Vec<InventorySnapshotNode>, InventorySnapshotDecodeError> {
    let mut ids = HashSet::with_capacity(rows.len());
    let mut nodes = Vec::with_capacity(rows.len());
    for row in rows {
        let node = decode_node_row(row)?;
        if !ids.insert(node.id) {
            return Err(InventorySnapshotDecodeError::DuplicateNode { id: node.id });
        }
        nodes.push(node);
    }
    Ok(nodes)
}

fn require_role<'a>(
    nodes: &HashMap<Uuid, &'a InventorySnapshotNode>,
    id: Uuid,
    depth: i32,
    role: &str,
    drawer_id: &str,
) -> Result<&'a InventorySnapshotNode, InventorySnapshotDecodeError> {
    let node = nodes.get(&id).ok_or_else(|| InventorySnapshotDecodeError::InvalidAncestry {
        drawer_id: drawer_id.to_string(),
        detail: format!("{role} node {id} is absent"),
    })?;
    if node.depth != depth {
        return Err(InventorySnapshotDecodeError::InvalidAncestry {
            drawer_id: drawer_id.to_string(),
            detail: format!("{role} node {id} has depth {}, expected {depth}", node.depth),
        });
    }
    if node.lifecycle != 0 || node.tombstoned_at.is_some() {
        return Err(InventorySnapshotDecodeError::InvalidAncestry {
            drawer_id: drawer_id.to_string(),
            detail: format!("{role} node {id} is not active"),
        });
    }
    Ok(node)
}
