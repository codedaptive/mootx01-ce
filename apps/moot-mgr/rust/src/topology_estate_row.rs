// topology_estate_row.rs — TopologyEstateRow: one estate in `GET /api/topology/estates`.
// Twin of Swift TopologyEstateRow.

use serde::Serialize;

use crate::topology_edge_counts::TopologyEdgeCounts;
use crate::topology_snapshot_counts::TopologySnapshotCounts;

/// One estate row. A pending row omits every count key and `generatedTs` (absent, not
/// null).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TopologyEstateRow {
    /// The estate UUID exactly as `GET /api/estates` lists it.
    pub id: String,
    /// The estate display name.
    pub label: String,
    /// True for the first row only.
    pub primary: bool,
    #[serde(rename = "structurePending")]
    pub structure_pending: bool,
    #[serde(rename = "drawerCount", skip_serializing_if = "Option::is_none")]
    pub drawer_count: Option<usize>,
    #[serde(rename = "wingCount", skip_serializing_if = "Option::is_none")]
    pub wing_count: Option<usize>,
    #[serde(rename = "roomCount", skip_serializing_if = "Option::is_none")]
    pub room_count: Option<usize>,
    #[serde(rename = "communityCount", skip_serializing_if = "Option::is_none")]
    pub community_count: Option<usize>,
    #[serde(rename = "edgeCounts", skip_serializing_if = "Option::is_none")]
    pub edge_counts: Option<TopologyEdgeCounts>,
    #[serde(rename = "generatedTs", skip_serializing_if = "Option::is_none")]
    pub generated_ts: Option<String>,
}

impl TopologyEstateRow {
    /// A row carrying `counts`, or a pending row when there are none.
    pub fn new(id: String, label: String, primary: bool, counts: Option<TopologySnapshotCounts>) -> Self {
        let Some(c) = counts else {
            return Self {
                id,
                label,
                primary,
                structure_pending: true,
                drawer_count: None,
                wing_count: None,
                room_count: None,
                community_count: None,
                edge_counts: None,
                generated_ts: None,
            };
        };
        Self {
            id,
            label,
            primary,
            structure_pending: false,
            drawer_count: Some(c.drawer_count),
            wing_count: Some(c.wing_count),
            room_count: Some(c.room_count),
            community_count: Some(c.community_count),
            edge_counts: Some(c.edge_counts),
            generated_ts: c.generated_ts,
        }
    }
}
