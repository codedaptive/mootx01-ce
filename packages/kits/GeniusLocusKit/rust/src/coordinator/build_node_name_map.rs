//! `build_node_name_map`: Build a lookup map from parent_node_id to (wing_name, room_name) for all
//! drawers.

use super::*;

/// Build a lookup map from parent_node_id to (wing_name, room_name)
/// for all drawers. Uses the coordinator's `node_stores` registry
/// — `estate.node_store` is `pub(crate)` in LocusKit
/// and not accessible from GeniusLocusKit.
///
/// A parent at depth 3 is a chest (ADR-026): it resolves to its room's
/// names, never the chest's range-hex name, as Swift LocusKit's
/// `resolveNodeNames` does. Missing or malformed ids are omitted.
pub(super) fn build_node_name_map(
    ns: Option<&Arc<locus_kit::node_store::NodeStore>>,
    drawers: &[Drawer],
) -> std::collections::HashMap<String, (String, String)> {
    let mut map = std::collections::HashMap::new();
    let ns = match ns {
        Some(ns) => ns,
        None => return map,
    };
    for drawer in drawers {
        if map.contains_key(&drawer.parent_node_id) {
            continue;
        }
        let room_uuid = match Uuid::parse_str(&drawer.parent_node_id) {
            Ok(u) => u,
            Err(_) => continue,
        };
        let room_node = match ns.get_node(room_uuid) {
            Ok(Some(n)) if n.depth == locus_kit::node_store::NodeStore::CHEST_DEPTH => {
                match n.parent_id.and_then(|pid| ns.get_node(pid).ok().flatten()) {
                    Some(room) => room,
                    None => continue,
                }
            }
            Ok(Some(n)) => n,
            _ => continue,
        };
        let room_name = room_node.display_name.clone();
        let wing_name = room_node
            .parent_id
            .and_then(|pid| ns.get_node(pid).ok().flatten())
            .map(|n| n.display_name)
            .unwrap_or_default();
        map.insert(drawer.parent_node_id.clone(), (wing_name, room_name));
    }
    map
}
