// Tests: estate_node_tree_assembler/assemble_tests.rs, mounted at the end of this file.

use super::assembler_wing::AssemblerWing;
use super::tally::Tally;
use crate::coordinator::{EstateNodeTree, EstateTreeDrawerGroup, EstateTreeNode, EstateTreeNodeKind};

/// Builds the pre-order tree. A node is hidden exactly when its subtree has no
/// visible drawer; a hidden node, and every chest, carries no display name.
/// Counts are summed, never capped or split (S-517 item 2).
pub(in crate::coordinator) fn assemble(root_id: &str, wings: Vec<AssemblerWing>) -> EstateNodeTree {
    let mut nodes = Vec::new();
    for wing in wings {
        let mut wing_tally = Tally::default();
        let mut subtree = Vec::new();
        for room in wing.rooms {
            let room_tally = room.chests.iter().fold(room.direct, |sum, chest| sum.add(chest.tally));
            let mut room_node = node(&room.id, &wing.id, EstateTreeNodeKind::Room, room_tally, Some(room.name));
            room_node.direct_drawers = (room.direct.live > 0).then_some(EstateTreeDrawerGroup {
                live_drawer_count: room.direct.live,
                is_hidden: room.direct.visible == 0,
            });
            subtree.push(room_node);
            for chest in room.chests {
                subtree.push(node(&chest.id, &room.id, EstateTreeNodeKind::Chest, chest.tally, None));
            }
            wing_tally = wing_tally.add(room_tally);
        }
        nodes.push(node(&wing.id, root_id, EstateTreeNodeKind::Wing, wing_tally, Some(wing.name)));
        nodes.append(&mut subtree);
    }
    EstateNodeTree { root_id: root_id.to_string(), nodes }
}

fn node(id: &str, parent_id: &str, kind: EstateTreeNodeKind, tally: Tally, name: Option<String>) -> EstateTreeNode {
    let is_hidden = tally.visible == 0;
    EstateTreeNode {
        id: id.to_string(),
        parent_id: parent_id.to_string(),
        depth: match kind {
            EstateTreeNodeKind::Wing => 1,
            EstateTreeNodeKind::Room => 2,
            EstateTreeNodeKind::Chest => 3,
        },
        kind,
        live_drawer_count: tally.live,
        is_hidden,
        display_name: name.filter(|_| !is_hidden),
        direct_drawers: None,
    }
}

#[cfg(test)]
#[path = "assemble_tests.rs"]
mod tests;
