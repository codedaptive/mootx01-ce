//! `HNSWIndex`: whether a graph exists, and its rows for the `hnsw_graph` table.

use super::*;

impl HNSWIndex {
    // MARK: - Persistence (hnsw_graph table)

    /// True when the graph has at least one live node (entry_point is set).
    ///
    /// Used by `VectorStore.load_hnsw_graph_if_present` to detect an empty
    /// reconstruction (all nodes had deleted vectors).
    pub fn has_graph(&self) -> bool {
        self.entry_point.is_some()
    }

    /// Serialise the current HNSW graph to row form for SQLite persistence.
    ///
    /// Tombstoned nodes are excluded (compact layout). Neighbour indices are
    /// remapped from the internal (possibly fragmented) address space to
    /// compact sequential indices so the persisted rows form a self-consistent
    /// graph. One `GraphRow` is emitted per (live node, layer) pair.
    ///
    /// Returns an empty Vec when the graph is empty.
    pub fn graph_rows(&self) -> Vec<GraphRow> {
        // Build a compact index over live nodes only.
        let live: Vec<usize> = self.nodes.iter()
            .enumerate()
            .filter(|(_, n)| !n.tombstoned)
            .map(|(i, _)| i)
            .collect();

        if live.is_empty() {
            return Vec::new();
        }

        // old internal index → compact index mapping.
        let mut old_to_new: std::collections::HashMap<i32, i32> =
            std::collections::HashMap::with_capacity(live.len());
        for (new_idx, &old_idx) in live.iter().enumerate() {
            old_to_new.insert(old_idx as i32, new_idx as i32);
        }

        let mut rows = Vec::new();
        for (new_idx, &old_idx) in live.iter().enumerate() {
            let node = &self.nodes[old_idx];
            for (layer, neighbours) in node.neighbours.iter().enumerate() {
                // Remap neighbour indices: skip tombstoned neighbours (absent from map).
                let remapped: Vec<i32> = neighbours.iter()
                    .filter_map(|&n| old_to_new.get(&n).copied())
                    .collect();

                // Pack as little-endian i32 BLOB.
                let mut blob = Vec::with_capacity(remapped.len() * 4);
                for n in &remapped {
                    blob.extend_from_slice(&n.to_le_bytes());
                }

                rows.push(GraphRow {
                    node_idx: new_idx as i32,
                    node_id: node.item_id.clone(),
                    layer,
                    neighbours_blob: blob,
                    // Emit the graph's generation so VectorStore can filter rows
                    // by serving generation at load time.
                    generation: self.generation,
                });
            }
        }
        rows
    }
}
