// topology_projection/bridge_key.rs
//
// The `BridgeKey` struct.

#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub(super) struct BridgeKey {
    pub(super) level: String,
    pub(super) source: String,
    pub(super) target: String,
    pub(super) edge_type: String,
}
