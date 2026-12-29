// autonomic_governor/topology_containment.rs
//
// The `TopologyContainment` struct and its build.

use std::collections::{HashMap, HashSet};

use genius_locus_kit::coordinator::{EstateNodeTree, EstateTreeNode, EstateTreeNodeKind};
use locus_kit::drawer::Drawer;
use serde_json::{json, Value};

use super::topology_drawer_dead::topology_drawer_dead;

/// The most drawers one chest group holds. A chest past it is split into
/// consecutive groups of this size, so no group a client draws is larger than
/// the chest capacity the placement rules work to.
const TOPOLOGY_CHEST_GROUP_CAPACITY: usize = 500;

/// The snapshot's containment: the wings, rooms and chest groups as wire
/// objects in GLK tree pre-order, and where each drawer sits.
#[derive(Debug, Default, PartialEq)]
pub(super) struct TopologyContainment {
    pub(super) wings: Vec<Value>,
    pub(super) rooms: Vec<Value>,
    pub(super) chest_groups: Vec<Value>,
    /// Drawer id (as stored) -> (room id, chest group id). A drawer whose
    /// parent is neither a room nor a chest of the tree has no entry; a drawer
    /// filed directly on a room has no chest group.
    pub(super) placements: HashMap<String, (String, Option<String>)>,
}

impl TopologyContainment {
    /// Build from GLK's node tree and every drawer row, tombstoned included.
    /// A wing's or room's `id`, `hidden` and `name`, and a room's `wingId`, are
    /// GLK's values verbatim. A room's `liveDrawerCount` counts the live drawers placed in it
    /// (filed on the room or in one of its chests), a wing's sums its rooms', and
    /// a chest group's counts its own; a drawer is live when
    /// `topology_drawer_dead` is false. A chest group's `hidden` is its chest's,
    /// and it never carries a name.
    pub(super) fn build(tree: &EstateNodeTree, drawers: &[Drawer]) -> Self {
        let rooms: HashSet<&str> = tree.nodes.iter()
            .filter(|n| n.kind == EstateTreeNodeKind::Room).map(|n| n.id.as_str()).collect();
        let chest_rooms: HashMap<&str, &str> = tree.nodes.iter()
            .filter(|n| n.kind == EstateTreeNodeKind::Chest)
            .map(|n| (n.id.as_str(), n.parent_id.as_str())).collect();
        let mut out = Self::default();
        let mut held: HashMap<&str, Vec<&Drawer>> = HashMap::new();
        let mut live: HashMap<&str, usize> = HashMap::new();
        for drawer in drawers {
            let parent = drawer.parent_node_id.to_lowercase();
            let room = if let Some((&chest, &room)) = chest_rooms.get_key_value(parent.as_str()) {
                held.entry(chest).or_default().push(drawer);
                room
            } else if let Some(&room) = rooms.get(parent.as_str()) {
                room
            } else {
                continue;
            };
            out.placements.insert(drawer.id.clone(), (room.to_owned(), None));
            *live.entry(room).or_insert(0) += usize::from(!topology_drawer_dead(drawer));
        }
        let mut wing_live: HashMap<&str, usize> = HashMap::new();
        for node in tree.nodes.iter().filter(|n| n.kind == EstateTreeNodeKind::Room) {
            *wing_live.entry(node.parent_id.as_str()).or_insert(0) +=
                live.get(node.id.as_str()).copied().unwrap_or(0);
        }
        let mut ordinals: HashMap<&str, usize> = HashMap::new();
        for node in &tree.nodes {
            match node.kind {
                EstateTreeNodeKind::Wing => out.wings.push(named(json!({
                    "id": node.id, "hidden": node.is_hidden,
                    "liveDrawerCount": wing_live.get(node.id.as_str()).copied().unwrap_or(0),
                }), node)),
                EstateTreeNodeKind::Room => out.rooms.push(named(json!({
                    "id": node.id, "wingId": node.parent_id,
                    "liveDrawerCount": live.get(node.id.as_str()).copied().unwrap_or(0),
                    "hidden": node.is_hidden,
                }), node)),
                EstateTreeNodeKind::Chest => {
                    let ordinal = ordinals.entry(node.parent_id.as_str()).or_insert(0);
                    let drawers = held.remove(node.id.as_str()).unwrap_or_default();
                    out.push_chest(node, drawers, ordinal);
                }
            }
        }
        out
    }

    /// One chest's groups: its drawers in drawer-id order, chunked at the
    /// capacity; a chest with no drawers gives one empty group. A drawer is
    /// live unless it has a tombstone instant or its state is tombstoned. `ordinal` is
    /// the room's next group ordinal and advances once per group.
    fn push_chest(&mut self, chest: &EstateTreeNode, mut drawers: Vec<&Drawer>, ordinal: &mut usize) {
        drawers.sort_by(|a, b| a.id.cmp(&b.id));
        let chunks: Vec<&[&Drawer]> = if drawers.is_empty() {
            vec![&[]]
        } else {
            drawers.chunks(TOPOLOGY_CHEST_GROUP_CAPACITY).collect()
        };
        for chunk in chunks {
            let id = format!("{}/{}", chest.parent_id, ordinal);
            *ordinal += 1;
            for drawer in chunk {
                if let Some(placement) = self.placements.get_mut(&drawer.id) {
                    placement.1 = Some(id.clone());
                }
            }
            self.chest_groups.push(json!({
                "id": id,
                "roomId": chest.parent_id,
                "liveDrawerCount": chunk.iter()
                    .filter(|d| !topology_drawer_dead(d)).count(),
                "hidden": chest.is_hidden,
            }));
        }
    }
}

/// `object` with GLK's display name added under `name`; the key is absent
/// when GLK gives no name.
fn named(mut object: Value, node: &EstateTreeNode) -> Value {
    if let Some(name) = &node.display_name {
        object["name"] = Value::String(name.clone());
    }
    object
}

#[cfg(test)]
#[path = "topology_containment_tests.rs"]
mod tests;
