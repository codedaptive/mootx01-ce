// topology_wire_room.rs — TopologyWireRoom: one room row of the `/api/graph` v4 levels.
// Twin of Swift TopologyWireRoom.

use serde::Serialize;

use crate::topology_container_tallies::TopologyContainerTallies;
use crate::topology_level_container_decode::TopologyLevelContainerDecode;

/// A room. Absent keys are omitted, never null.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopologyWireRoom {
    pub id: String,
    /// The snapshot's `wingId`; absent only when the snapshot gives the room none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wing_id: Option<String>,
    /// The room's name; absent when the room is hidden or has none (R-354).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub hidden: bool,
    pub chest_group_count: usize,
    /// The snapshot's `liveDrawerCount`.
    pub drawer_count: i64,
    pub tunnel_count: usize,
    pub kg_fact_count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_ts: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_active_ts: Option<String>,
}

impl TopologyWireRoom {
    /// The row for `room`, which has `chest_group_count` chest groups; `tallies` is `None`
    /// when no drawer is placed in it.
    pub fn new(
        room: &TopologyLevelContainerDecode,
        chest_group_count: usize,
        tallies: Option<&TopologyContainerTallies>,
    ) -> Self {
        let tallies = tallies.cloned().unwrap_or_default();
        Self {
            id: room.id.clone(),
            wing_id: room.wing_id.clone(),
            label: room.label(),
            hidden: room.hidden,
            chest_group_count,
            drawer_count: room.live_drawer_count,
            tunnel_count: tallies.tunnel_count,
            kg_fact_count: tallies.kg_fact_count,
            created_ts: tallies.created_ts,
            last_active_ts: tallies.last_active_ts,
        }
    }
}
