//! `EstateCoordinator::try_resolve_drawer_node_names`: drawer `parent_node_id`
//! values to `(wing, room)` display names, with every read failure returned.
//! Twin of Swift `GeniusLocusKit.resolveNodeNames(_:parentNodeIds:)`. Covered
//! by rust/tests/integration/resolve_drawer_node_names_errors.rs.

use std::collections::{HashMap, HashSet};

use locus_kit::node::Node;
use locus_kit::node_store::NodeStore;
use uuid::Uuid;

use super::{remap, EstateCoordinator, EstateHandle, VerbDispatchError};

const VERB: &str = "resolveNodeNames";

fn read(nodes: &NodeStore, id: Uuid) -> Result<Option<Node>, VerbDispatchError> {
    nodes.get_node(id).map_err(|e| VerbDispatchError::Verb(remap(VERB, "", e)))
}

/// The room a parent node stands for: a room is itself; a chest (depth 3,
/// ADR-026) is its stored parent room. `None` when a chest has no parent or
/// its room row is gone.
fn room_of(nodes: &NodeStore, node: Node) -> Result<Option<Node>, VerbDispatchError> {
    if node.depth != NodeStore::CHEST_DEPTH {
        return Ok(Some(node));
    }
    match node.parent_id {
        None => Ok(None),
        Some(room_id) => read(nodes, room_id),
    }
}

impl EstateCoordinator {
    /// Resolve `parent_node_id` values to human-readable `(wing, room)`
    /// display-name pairs using the estate's node tree.
    ///
    /// For each unique `parent_node_id` in `node_ids`, looks up the node via
    /// the estate's `NodeStore`. A room (depth 2) resolves to its own name
    /// and its parent wing's (depth 1). A chest (depth 3, ADR-026) resolves
    /// to its parent room's names, never the chest's range-hex name, as
    /// Swift LocusKit's `resolveNodeNames` does. Returns a map keyed by the
    /// input `parent_node_id` whose values are
    /// `(wing_display_name, room_display_name)`.
    ///
    /// An ID that is not a UUID, names no node, or is a chest with no stored
    /// room is absent from the map. A room with no parent or no stored wing
    /// row resolves with an empty wing name. An open estate with no node
    /// store yields an empty map.
    ///
    /// # Errors
    /// `EstateNotOpen` when the handle is not in the registry (a quiesced
    /// estate still resolves); any `NodeStore` read failure is returned as
    /// `Verb(remap(..))`, never skipped.
    ///
    /// Cost: one `get_node` per unique parent, one more per chest for its
    /// room, and one per unique wing. Chests never nest (max depth 3), so
    /// the total stays bounded.
    pub fn try_resolve_drawer_node_names(
        &self,
        handle: &EstateHandle,
        node_ids: &[String],
    ) -> Result<HashMap<String, (String, String)>, VerbDispatchError> {
        if !self.registry.contains_key(handle) {
            return Err(VerbDispatchError::EstateNotOpen { estate_uuid: handle.estate_uuid });
        }
        let Some(nodes) = self.node_stores.get(handle) else {
            return Ok(HashMap::new());
        };
        let unique: HashSet<&str> = node_ids.iter().map(String::as_str).collect();
        // Many rooms share a wing: read each wing once.
        let mut wing_cache: HashMap<Uuid, String> = HashMap::new();
        let mut result = HashMap::new();
        for id in unique {
            let Ok(node_id) = Uuid::parse_str(id) else { continue };
            let Some(node) = read(nodes, node_id)? else { continue };
            let Some(room) = room_of(nodes, node)? else { continue };
            let wing = match room.parent_id {
                None => String::new(),
                Some(wing_id) => match wing_cache.get(&wing_id) {
                    Some(name) => name.clone(),
                    None => {
                        let name = read(nodes, wing_id)?.map(|n| n.display_name).unwrap_or_default();
                        wing_cache.insert(wing_id, name.clone());
                        name
                    }
                },
            };
            result.insert(id.to_string(), (wing, room.display_name));
        }
        Ok(result)
    }
}
