use super::build_node_name_map::build_node_name_map;
use genius_locus_kit::{coordinator::EstateCoordinator, handle::EstateHandle};
use locus_kit::drawer::Drawer;

/// Resolve a batch of drawer parent_node_ids to (wing_name, room_name)
/// pairs using the estate's NodeStore. The Drawer struct carries no wing/room
/// strings; consumers obtain display names from the node tree.
///
/// Returns an empty map when the estate has no node store. Callers fall back
/// to empty strings for unresolved IDs.
pub fn resolve_drawer_node_names(
    coordinator: &EstateCoordinator,
    handle: &EstateHandle,
    drawers: &[Drawer],
) -> std::collections::HashMap<String, (String, String)> {
    let estate = match coordinator.estate_for(handle) {
        Ok(e) => e,
        Err(_) => return std::collections::HashMap::new(),
    };
    let ns = match estate.node_store() {
        Some(ns) => ns,
        None => return std::collections::HashMap::new(),
    };
    build_node_name_map(ns, drawers)
}
