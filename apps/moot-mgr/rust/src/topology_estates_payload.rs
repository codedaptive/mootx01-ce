// topology_estates_payload.rs — TopologyEstatesPayload: the `GET /api/topology/estates` body,
// `{"wireShape":"topology-v4","estates":[...]}`. Twin of Swift TopologyEstatesPayload.
//
// Only estate ids, display names, counts and timestamps cross this surface (R-354).

use serde::Serialize;

use crate::admin_payloads::EstateAdminEntry;
use crate::topology_estate_row::TopologyEstateRow;
use crate::topology_snapshot_counts::TopologySnapshotCounts;

/// The topology estates payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TopologyEstatesPayload {
    #[serde(rename = "wireShape")]
    pub wire_shape: &'static str,
    pub estates: Vec<TopologyEstateRow>,
}

impl TopologyEstatesPayload {
    /// The wire shape this payload declares.
    pub const WIRE_SHAPE: &'static str = "topology-v4";

    /// One row per entry of `hosted`, in its order, each with its snapshot counts; `None`
    /// counts make the row pending. Twin of Swift `TopologyEstatesPayload(hosted:)`.
    pub fn build<'a>(
        hosted: impl IntoIterator<Item = (&'a EstateAdminEntry, Option<TopologySnapshotCounts>)>,
    ) -> Self {
        let estates = hosted
            .into_iter()
            .enumerate()
            .map(|(index, (entry, counts))| {
                TopologyEstateRow::new(entry.estate_uuid.clone(), entry.estate_name.clone(), index == 0, counts)
            })
            .collect();
        Self { wire_shape: Self::WIRE_SHAPE, estates }
    }
}
