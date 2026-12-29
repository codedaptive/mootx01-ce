// brain/anomaly_flag_sweep/containers_of.rs — every container of a room, with
// live counts.

use locus_kit::{error::LocusKitError, estate::Estate};

use super::AnomalyContainer;

/// Every container of a room, from the tree (chests, plus the room itself
/// while it holds drawers directly), with live counts.
pub(crate) fn containers_of(estate: &Estate, wing: &str, room: &str) -> Result<Vec<(AnomalyContainer, usize)>, LocusKitError> {
    Ok(estate
        .containers_in(wing, room)?
        .into_iter()
        .map(|r| (AnomalyContainer { node_id: r.chest_node_id, wing: wing.to_string(), room: room.to_string() }, r.count))
        .collect())
}
