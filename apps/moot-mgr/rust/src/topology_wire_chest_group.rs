// topology_wire_chest_group.rs — TopologyWireChestGroup: one chest group of the `/api/graph`
// room level. Twin of Swift TopologyWireChestGroup.
//
// A chest group never carries a label: GLK gives it none, and its id is `<roomId>/<n>`.

use serde::Serialize;

use crate::topology_level_container_decode::TopologyLevelContainerDecode;

/// A chest group of the focused room.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopologyWireChestGroup {
    pub id: String,
    pub room_id: String,
    pub hidden: bool,
    /// The snapshot's `liveDrawerCount`.
    pub drawer_count: i64,
}

impl TopologyWireChestGroup {
    /// The row for `group`, a chest group of room `room_id`.
    pub fn new(group: &TopologyLevelContainerDecode, room_id: &str) -> Self {
        Self {
            id: group.id.clone(),
            room_id: room_id.to_string(),
            hidden: group.hidden,
            drawer_count: group.live_drawer_count,
        }
    }
}
