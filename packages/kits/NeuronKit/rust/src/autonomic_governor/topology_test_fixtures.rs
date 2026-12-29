//! Shared setup for the governor's topology tests: estate trees, tree nodes and drawers.

use genius_locus_kit::coordinator::{EstateNodeTree, EstateTreeNode, EstateTreeNodeKind};
use locus_kit::drawer::Drawer;

pub(super) fn tree_node(kind: EstateTreeNodeKind, id: &str, parent_id: &str, live: usize, hidden: bool, name: Option<&str>) -> EstateTreeNode {
    let depth = match kind { EstateTreeNodeKind::Wing => 1, EstateTreeNodeKind::Room => 2, EstateTreeNodeKind::Chest => 3 };
    EstateTreeNode {
        id: id.into(), parent_id: parent_id.into(), depth, kind, live_drawer_count: live,
        is_hidden: hidden, display_name: name.map(str::to_owned), direct_drawers: None,
    }
}

/// Wing "w" holding room "r1" (no chests) and room "r2" with chests "c1", "c2".
pub(super) fn tree(chest_hidden: bool) -> EstateNodeTree {
    use EstateTreeNodeKind::{Chest, Room, Wing};
    EstateNodeTree { root_id: "root".into(), nodes: vec![
        tree_node(Wing, "w", "root", 9, false, Some("Wing")),
        tree_node(Room, "r1", "w", 2, false, Some("First")),
        tree_node(Room, "r2", "w", 7, chest_hidden, None),
        tree_node(Chest, "c1", "r2", 7, chest_hidden, Some("Private chest")),
        tree_node(Chest, "c2", "r2", 0, chest_hidden, None),
    ] }
}

pub(super) fn drawer(id: &str, parent: &str) -> Drawer {
    Drawer::new(id, "content", parent, "test", 1_700_000_000, "model")
}

/// A tree with no nodes, for token tests that need none.
pub(super) fn empty_tree() -> genius_locus_kit::coordinator::EstateNodeTree {
    genius_locus_kit::coordinator::EstateNodeTree { root_id: String::new(), nodes: Vec::new() }
}
