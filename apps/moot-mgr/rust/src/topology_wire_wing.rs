// topology_wire_wing.rs — TopologyWireWing: one wing row of the `/api/graph` v4 levels.
// Twin of Swift TopologyWireWing.

use serde::Serialize;

use crate::topology_container_tallies::TopologyContainerTallies;
use crate::topology_level_container_decode::TopologyLevelContainerDecode;

/// A wing. Absent keys are omitted, never null.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopologyWireWing {
    pub id: String,
    /// The wing's name; absent when the wing is hidden or has none (R-354).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub hidden: bool,
    pub room_count: usize,
    /// The snapshot's `liveDrawerCount`.
    pub drawer_count: i64,
    pub tunnel_count: usize,
    pub kg_fact_count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_ts: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_active_ts: Option<String>,
}

impl TopologyWireWing {
    /// The row for `wing`, which has `room_count` rooms; `tallies` is `None` when no drawer
    /// is placed in it.
    pub fn new(
        wing: &TopologyLevelContainerDecode,
        room_count: usize,
        tallies: Option<&TopologyContainerTallies>,
    ) -> Self {
        let tallies = tallies.cloned().unwrap_or_default();
        Self {
            id: wing.id.clone(),
            label: wing.label(),
            hidden: wing.hidden,
            room_count,
            drawer_count: wing.live_drawer_count,
            tunnel_count: tallies.tunnel_count,
            kg_fact_count: tallies.kg_fact_count,
            created_ts: tallies.created_ts,
            last_active_ts: tallies.last_active_ts,
        }
    }
}
