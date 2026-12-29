// topology_level_payload.rs — TopologyLevelPayload: the `/api/graph` body for
// `level=wings|wing|room` (wire shape "topology-v4"). Twin of Swift TopologyLevelPayload.
//
// Only ids, the names of containers that are not hidden, counts, words and timestamps cross
// this surface (R-354). Absent keys are omitted, never null.

use serde::Serialize;

use crate::topology_wire_bridge::TopologyWireBridge;
use crate::topology_wire_chest_group::TopologyWireChestGroup;
use crate::topology_wire_drawer::TopologyWireDrawer;
use crate::topology_wire_edge::TopologyWireEdge;
use crate::topology_wire_room::TopologyWireRoom;
use crate::topology_wire_wing::TopologyWireWing;

/// One v4 level.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopologyLevelPayload {
    pub wire_shape: &'static str,
    /// "wings", "wing" or "room".
    pub level: &'static str,
    /// The focused wing or room id; absent on `wings`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focus: Option<String>,
    /// The `estate` query value, or "all" when it is absent or empty.
    pub estate: String,
    pub structure_pending: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated_ts: Option<String>,
    /// The snapshot's drawers, placed or not.
    pub total_drawer_count: usize,
    /// True when a level's bound cut its bridges, drawers or edges.
    pub truncated: bool,
    pub wings: Vec<TopologyWireWing>,
    pub rooms: Vec<TopologyWireRoom>,
    pub chest_groups: Vec<TopologyWireChestGroup>,
    pub drawers: Vec<TopologyWireDrawer>,
    pub edges: Vec<TopologyWireEdge>,
    pub wing_bridges: Vec<TopologyWireBridge>,
    pub room_bridges: Vec<TopologyWireBridge>,
}

impl TopologyLevelPayload {
    /// The wire shape this payload declares.
    pub const WIRE_SHAPE: &'static str = "topology-v4";

    /// The level with every array empty, no `generatedTs`, no drawers counted and nothing
    /// cut. An empty or absent `estate` reads "all".
    pub fn empty(level: &'static str, focus: Option<&str>, estate: Option<&str>, structure_pending: bool) -> Self {
        Self {
            wire_shape: Self::WIRE_SHAPE,
            level,
            focus: focus.map(str::to_string),
            estate: estate.filter(|estate| !estate.is_empty()).unwrap_or("all").to_string(),
            structure_pending,
            generated_ts: None,
            total_drawer_count: 0,
            truncated: false,
            wings: Vec::new(),
            rooms: Vec::new(),
            chest_groups: Vec::new(),
            drawers: Vec::new(),
            edges: Vec::new(),
            wing_bridges: Vec::new(),
            room_bridges: Vec::new(),
        }
    }
}
