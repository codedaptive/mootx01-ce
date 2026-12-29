//! One node of `EstateNodeTree`. Twin of Swift `EstateTreeNode`.
//! Covered by rust/tests/integration/estate_node_tree_tests.rs.

use super::{EstateTreeDrawerGroup, EstateTreeNodeKind};

/// A wing, room or chest with its subtree's live drawer count and whether
/// any of those drawers may be shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstateTreeNode {
    /// Lowercase hyphenated UUID.
    pub id: String,
    /// Lowercase; a wing's parent is the estate root node.
    pub parent_id: String,
    /// 1 wing, 2 room, 3 chest.
    pub depth: i32,
    pub kind: EstateTreeNodeKind,
    /// Live drawers in the node's subtree.
    pub live_drawer_count: usize,
    /// True exactly when no drawer in the subtree is bulk-exportable, so a
    /// node with no live drawer is hidden.
    pub is_hidden: bool,
    /// The node's display name; `None` when hidden, and always `None` for a
    /// chest, whose name is a placement key, not a user's word (R-361).
    pub display_name: Option<String>,
    /// Rooms only: the drawers filed directly on the room; `None` when there
    /// are none.
    pub direct_drawers: Option<EstateTreeDrawerGroup>,
}
