// brain/anomaly_flag_sweep/anomaly_container.rs — one unit of the anomaly
// sweep: a container and its room.

/// One unit of the anomaly sweep: a container (a chest, or a room holding
/// drawers directly) and the room it belongs to.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AnomalyContainer {
    /// The container node id, the drawers' `parent_node_id`.
    pub node_id: String,
    pub wing: String,
    pub room: String,
}
