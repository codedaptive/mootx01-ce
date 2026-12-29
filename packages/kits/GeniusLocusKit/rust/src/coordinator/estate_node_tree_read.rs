//! `EstateCoordinator::estate_node_tree`: the estate's wings, rooms and chests
//! with true live counts and a hidden flag. Twin of Swift
//! `GeniusLocusKit.estateNodeTree(in:)`. Covered by
//! rust/tests/integration/estate_node_tree_tests.rs.

use locus_kit::estate::Estate;
use locus_kit::node_store::NodeStore;
use uuid::Uuid;

use super::estate_node_tree_assembler::{assemble, AssemblerChest, AssemblerRoom, AssemblerWing, Tally};
use super::{EstateCoordinator, EstateHandle, EstateNodeTree, GeniusLocusKitError};

fn failure(error: impl std::fmt::Display) -> GeniusLocusKitError {
    GeniusLocusKitError::UnderlyingEstateFailure { reason: error.to_string() }
}

impl EstateCoordinator {
    /// The estate's node tree in pre-order (each wing, its rooms, each room
    /// followed by its chests). Every container is read once; its live count
    /// and its visible count (drawers whose sensitivity is bulk-exportable)
    /// come from the same rows. An estate with no node store or no root node
    /// answers an empty tree.
    ///
    /// # Errors
    /// `EstateNotOpen` for a stale handle; `UnderlyingEstateFailure` when a
    /// node or drawer read fails.
    pub fn estate_node_tree(&self, handle: &EstateHandle) -> Result<EstateNodeTree, GeniusLocusKitError> {
        let estate = self.estate_for(handle)?;
        let empty = EstateNodeTree { root_id: String::new(), nodes: Vec::new() };
        let Some(nodes) = self.node_stores.get(handle) else { return Ok(empty) };
        let Some(root) = nodes.root_node().map_err(failure)? else { return Ok(empty) };
        let mut wings = Vec::new();
        for wing in children_at(nodes, root.id, 1)? {
            let mut rooms = Vec::new();
            for room in children_at(nodes, wing.id, 2)? {
                let mut chests = Vec::new();
                for chest in nodes.active_chests(room.id).map_err(failure)? {
                    let id = chest.id.to_string();
                    chests.push(AssemblerChest { tally: tally(estate, &id)?, id });
                }
                let id = room.id.to_string();
                rooms.push(AssemblerRoom { direct: tally(estate, &id)?, id, name: room.display_name, chests });
            }
            wings.push(AssemblerWing { id: wing.id.to_string(), name: wing.display_name, rooms });
        }
        Ok(assemble(&root.id.to_string(), wings))
    }
}

/// Active children of `parent` at `depth`, in lookup-name order.
fn children_at(nodes: &NodeStore, parent: Uuid, depth: i32) -> Result<Vec<locus_kit::node::Node>, GeniusLocusKitError> {
    let children = nodes.child_nodes(parent).map_err(failure)?;
    Ok(children.into_iter().filter(|n| n.depth == depth).collect())
}

/// One read of a container's live drawers: the row count, and how many of
/// those rows decode to a bulk-exportable sensitivity.
fn tally(estate: &Estate, container_id: &str) -> Result<Tally, GeniusLocusKitError> {
    let drawers = estate.drawers_in_container(container_id).map_err(failure)?;
    let visible = drawers.iter().filter(|d| d.adjective_sensitivity().is_bulk_exportable()).count();
    Ok(Tally { live: drawers.len(), visible })
}
