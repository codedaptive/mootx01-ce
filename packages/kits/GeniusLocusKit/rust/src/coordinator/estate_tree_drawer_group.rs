//! The drawers filed directly on a room. Twin of Swift `EstateTreeDrawerGroup`.
//! Covered by rust/tests/integration/estate_node_tree_tests.rs.

/// The live drawers a room holds directly, beside its chests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstateTreeDrawerGroup {
    /// The true count of live drawers filed on the room itself: never capped
    /// at chest capacity, never split (S-517 item 2).
    pub live_drawer_count: usize,
    /// True when none of those drawers is bulk-exportable.
    pub is_hidden: bool,
}
