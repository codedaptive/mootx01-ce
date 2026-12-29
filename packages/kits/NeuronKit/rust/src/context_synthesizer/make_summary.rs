// context_synthesizer/make_summary.rs
//
// The `make_summary` function.

use crate::hybrid_recall::DrawerRow;

use super::DrawerRowMeta;
use super::meta_or_default::meta_or_default;
use super::most_frequent::most_frequent;

/// One-line summary naming row count and the dominant parent node. Stable
/// across runs. Reads the parent node id (node-tree anchor), not wing/room.
pub fn make_summary(rows: &[DrawerRow], meta: &[DrawerRowMeta]) -> String {
    let count = rows.len();
    let nodes: Vec<String> = (0..rows.len())
        .map(|i| meta_or_default(meta, i).parent_node_id)
        .collect();
    let top_node = most_frequent(&nodes).unwrap_or_else(|| "(no node)".to_string());
    format!("{} drawers; dominant node {}.", count, top_node)
}
