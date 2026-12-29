//! `HNSWIndex`: tombstones, entry-point repair, compaction and clear.

use super::*;

impl HNSWIndex {
    // MARK: - Maintenance duties

    /// Tombstone a node by item_id (pre-step for BETA compaction).
    ///
    /// Tombstoned nodes are excluded from search results and skipped during
    /// graph traversal. Dead edges pointing to a tombstone are not immediately
    /// removed; they are cleaned up during the next `compact()` call. This is
    /// the "wear" model: tombstones accumulate until BETA.
    pub fn tombstone(&mut self, item_id: &str) {
        if let Some(&idx) = self.node_index.get(item_id) {
            self.nodes[idx as usize].tombstoned = true;
            // Entry-point invariant: tombstoning the entry
            // node must re-seed the entry point, or search goes dark for the
            // whole partition while live nodes remain.
            self.repair_entry_point();
        }
    }

    /// Re-seed `entry_point` if it refers to a tombstoned (or out-of-range)
    /// node.
    ///
    /// Invariant: whenever `live_count > 0`,
    /// `entry_point` refers to a live, non-tombstoned node. Called after any
    /// tombstoning mutation (`insert` upsert path, `tombstone`). Picks the
    /// live node with the most layers (its top layer becomes `max_layer`,
    /// keeping the search descent consistent); ties resolve to the
    /// lowest-index node for determinism. O(n) scan — only runs when the
    /// entry node was actually tombstoned, which is rare relative to inserts.
    /// With no live nodes left, the graph resets to the empty-entry state.
    pub(super) fn repair_entry_point(&mut self) {
        if let Some(ep) = self.entry_point {
            let i = ep as usize;
            if i < self.nodes.len() && !self.nodes[i].tombstoned {
                return; // entry point is live — nothing to repair
            }
        } else {
            return; // empty graph — nothing to repair
        }
        let mut best: Option<(usize, usize)> = None; // (top_layer, node idx)
        for (i, n) in self.nodes.iter().enumerate() {
            if n.tombstoned {
                continue;
            }
            let top = n.neighbours.len().saturating_sub(1);
            if best.map_or(true, |(bt, _)| top > bt) {
                best = Some((top, i));
            }
        }
        match best {
            Some((top, i)) => {
                self.entry_point = Some(i as i32);
                self.max_layer = top;
            }
            None => {
                self.entry_point = None;
                self.max_layer = 0;
            }
        }
    }

    /// Rebuild the graph from live nodes, dropping all tombstones (BETA duty).
    ///
    /// O(n log n) where n is the live count. Dead nodes and their inbound edges
    /// are permanently removed. The graph is rebuilt by `build_bulk` in the
    /// CONTENT-STABLE bulk build order (SPEC B-13b): live rows sorted by
    /// (vec_hash ASC, item_id ASC), so a bulk rebuild from the same row set
    /// produces the identical graph regardless of the original arrival order
    /// and of the thread count.
    pub fn compact(&mut self) {
        // Snapshot live nodes before clearing. A node with no usable vector
        // (NO_VECTOR_NORM) cannot be re-inserted at the graph's dimension and
        // is dropped, as an insert of it would be.
        let mut live: Vec<(u64, String, String, Vec<f32>)> = self
            .nodes
            .iter()
            .enumerate()
            .filter(|(i, n)| !n.tombstoned && self.norms[*i] != NO_VECTOR_NORM)
            .map(|(i, n)| {
                (
                    n.vec_hash,
                    n.item_id.clone(),
                    n.model_id.clone(),
                    self.node_vector(i).to_vec(),
                )
            })
            .collect();

        if live.is_empty() {
            self.clear();
            return;
        }

        // Content-stable bulk build order: (fnv1a64(payload bytes) ASC, item_id
        // ASC). Identical content yields an identical insertion sequence — and
        // therefore an identical graph — across independent rebuilds; item_id is
        // the backstop only for byte-identical (interchangeable) vectors.
        live.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

        // Parallel deterministic bulk build (see `build_bulk`); it clears the
        // graph first.
        let items = live.into_iter().map(|(_, id, model, floats)| (id, model, floats)).collect();
        self.build_bulk(items, default_build_threads());
    }

    /// Clear the entire graph (the first step of `build_bulk`; no cadence calls it).
    ///
    /// Drops all nodes, connections, vectors and norms. After `clear()`, the next
    /// `insert` or rebuild starts a
    /// fresh graph from an empty state. Generation is reset to 0; the caller
    /// (a store rebuild attempt, via set_generation) stamps it before persisting.
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.node_index.clear();
        self.entry_point = None;
        self.max_layer = 0;
        self.vector_stride = None;
        self.vectors.clear();
        self.norms.clear();
        self.generation = 0;
    }
}
