// maintenance_cycle/node_invariant_row.rs
//
// The `NodeInvariantRow` struct.

/// One drawer's node-tree data for node-tree integrity invariant verification. The
/// adapter populates these from the live Cluster-A drawers of the same scan
/// the decay check reads (accepted drawers included); the daemon verifies
/// I-NT-3 (non-empty parent_node_id).
#[derive(Clone, Debug, PartialEq)]
pub struct NodeInvariantRow {
    pub drawer_id: String,
    pub parent_node_id: String,
}
