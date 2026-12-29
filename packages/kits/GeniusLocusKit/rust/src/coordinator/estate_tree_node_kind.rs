//! The kind of a node in `EstateNodeTree`. Twin of Swift `EstateTreeNodeKind`.
//! Covered by rust/tests/integration/estate_node_tree_tests.rs.

/// A wing (depth 1), a room (depth 2) or a chest (depth 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstateTreeNodeKind {
    Wing,
    Room,
    Chest,
}
