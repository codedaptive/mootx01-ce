// context_synthesizer/default_for_drawer_row_meta.rs
//
// `Default` for `DrawerRowMeta`.

use super::DrawerRowMeta;

impl Default for DrawerRowMeta {
    fn default() -> Self {
        Self {
            parent_node_id: "(no node)".to_string(),
            wing: "(no wing)".to_string(),
            room: "(no room)".to_string(),
            is_currently_believed: true,
            // 0 classifies as admissible (normal provenance sensitivity).
            provenance: 0,
        }
    }
}
