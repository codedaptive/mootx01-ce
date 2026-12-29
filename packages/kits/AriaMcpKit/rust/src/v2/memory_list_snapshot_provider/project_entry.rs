//! One inventory entry checked against its ancestry and projected to a
//! public row, with the provenance names only it reads.

use std::collections::HashMap;

use locus_kit::inventory_snapshot_decode::{InventorySnapshotEntry, InventorySnapshotNode};
use uuid::Uuid;

use crate::v2::memory_list::{MemoryListError, MemoryListSnapshotRow};

use super::inventory_unavailable::inventory_unavailable;
use super::public_projection;

pub(super) fn project_entry(
    entry: InventorySnapshotEntry,
    nodes: &HashMap<Uuid, InventorySnapshotNode>,
    omit_provenance: bool,
    event_time_iso: fn(i64) -> String,
) -> Result<MemoryListSnapshotRow, MemoryListError> {
    // Public memory-list identity is intentionally narrower than Locus's
    // general TEXT drawer key: a non-UUID key makes the complete v2 inventory
    // unavailable rather than being skipped or fabricated.
    let memory_id = Uuid::parse_str(&entry.drawer.id).map_err(|_| inventory_unavailable())?;
    // The parent is the room, or a chest under it: the public
    // inventory names rooms, so a chest parent hops to its room.
    let parent = nodes
        .get(&entry.drawer.parent_node_id)
        .ok_or_else(inventory_unavailable)?;
    let room = if parent.depth == 3 {
        let room_id = parent.parent_id.ok_or_else(inventory_unavailable)?;
        nodes.get(&room_id).ok_or_else(inventory_unavailable)?
    } else {
        parent
    };
    let wing_id = room.parent_id.ok_or_else(inventory_unavailable)?;
    let wing = nodes.get(&wing_id).ok_or_else(inventory_unavailable)?;
    let root_id = wing.parent_id.ok_or_else(inventory_unavailable)?;
    let root = nodes.get(&root_id).ok_or_else(inventory_unavailable)?;
    if root.parent_id.is_some()
        || room.depth != 2
        || wing.depth != 1
        || root.depth != 0
        || room.display_name != entry.room
        || wing.display_name != entry.wing
        || root.display_name != entry.root
    {
        return Err(inventory_unavailable());
    }

    let cluster_a = matches!(entry.drawer.adjective_bitmap & 0x3f, 0 | 1 | 2 | 3);
    let eligible = entry.drawer.is_eligible() && cluster_a;
    // This fixed sensitivity ceiling is deliberately independent of grants or
    // caller-provided elevation. Restricted and Secret rows never enter this
    // endpoint's public inventory.
    let bulk_visible = entry.drawer.is_bulk_visible();
    let provenance = provenance_name(entry.drawer.provenance)?;
    let projection = public_projection(
        memory_id,
        &event_time_iso(entry.drawer.event_time),
        Some(provenance),
        entry.drawer.subject.as_deref(),
        omit_provenance,
    );
    Ok(MemoryListSnapshotRow {
        memory_id,
        // Raw milliseconds: the listing orders on this value, not on the
        // second-precision event_time string rendered below.
        event_time: entry.drawer.event_time,
        // Estate identity is carried separately. The public ancestry contains
        // the user-facing wing and room; root was validated above but omitted.
        ancestry_ids: vec![wing.id, room.id],
        ancestry_names: vec![wing.display_name.clone(), room.display_name.clone()],
        eligibility_state: if eligible { "current" } else { "not_current" }.to_owned(),
        visibility_state: if bulk_visible {
            "bulk_exportable"
        } else {
            "not_bulk_exportable"
        }
        .to_owned(),
        projection,
    })
}

fn provenance_name(provenance: i64) -> Result<&'static str, MemoryListError> {
    match provenance & 0x3f {
        0 => Ok("user"),
        1 => Ok("observed"),
        2 => Ok("imported"),
        3 => Ok("canonical"),
        4 => Ok("derived"),
        5 => Ok("federation_aggregate"),
        6 => Ok("tier_aggregate"),
        7 => Ok("paired_estate"),
        8 => Ok("ambient"),
        9 => Ok("actuator"),
        _ => Err(inventory_unavailable()),
    }
}
