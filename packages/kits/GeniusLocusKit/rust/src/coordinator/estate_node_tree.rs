//! The estate's wing/room/chest tree. Twin of Swift `EstateNodeTree`.
//! Covered by rust/tests/integration/estate_node_tree_tests.rs.

use super::EstateTreeNode;

/// The estate's node tree in pre-order: each wing, then each of its rooms,
/// each room followed by its chests. An estate with no root node has an
/// empty `root_id` and no nodes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstateNodeTree {
    /// The estate root node's id, lowercase.
    pub root_id: String,
    pub nodes: Vec<EstateTreeNode>,
}
