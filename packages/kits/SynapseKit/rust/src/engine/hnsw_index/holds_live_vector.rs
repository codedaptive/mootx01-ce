//! `HNSWIndex::holds_live_vector`: whether the graph already serves an exact vector for an item.

use super::*;

impl HNSWIndex {
    /// True when the graph holds a LIVE node for `item_id` whose stored float32
    /// vector equals `vector` bit for bit.
    ///
    /// `node_index` keeps pointing at a node after `tombstone`, so the flag is
    /// checked here. A node marked `NO_VECTOR_NORM` holds placeholder zeros, not
    /// a vector, and never matches. Floats compare by bits: 0.0 and -0.0 differ,
    /// and a NaN equals the same NaN. A different length never matches.
    pub(crate) fn holds_live_vector(&self, item_id: &str, vector: &[f32]) -> bool {
        let Some(&node_id) = self.node_index.get(item_id) else {
            return false;
        };
        let idx = node_id as usize;
        if self.nodes[idx].tombstoned || self.norms[idx] == NO_VECTOR_NORM {
            return false;
        }
        let stored = self.node_vector(idx);
        stored.len() == vector.len()
            && stored.iter().zip(vector).all(|(a, b)| a.to_bits() == b.to_bits())
    }
}
