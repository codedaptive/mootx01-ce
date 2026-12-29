use locus_kit::{drawer::Drawer, node_store::NodeStore};
use std::sync::Arc;
use uuid::Uuid;

/// Build a lookup map from parent_node_id → (wing_name, room_name)
/// for the given drawers. Each room node (depth 2) yields its
/// display_name as the room name; its parent wing node (depth 1)
/// yields the wing name.
pub(super) fn build_node_name_map(
    ns: &Arc<NodeStore>,
    drawers: &[Drawer],
) -> std::collections::HashMap<String, (String, String)> {
    let mut map = std::collections::HashMap::new();
    for drawer in drawers {
        if map.contains_key(&drawer.parent_node_id) || drawer.parent_node_id.is_empty() {
            continue;
        }
        let room_uuid = match Uuid::parse_str(&drawer.parent_node_id) {
            Ok(u) => u,
            Err(_) => continue,
        };
        let room_node = match ns.get_node(room_uuid) {
            Ok(Some(n)) => n,
            _ => continue,
        };
        let wing_name = if let Some(wing_uuid) = room_node.parent_id {
            match ns.get_node(wing_uuid) {
                Ok(Some(w)) => w.display_name,
                _ => String::new(),
            }
        } else {
            String::new()
        };
        map.insert(drawer.parent_node_id.clone(), (wing_name, room_node.display_name));
    }
    map
}
