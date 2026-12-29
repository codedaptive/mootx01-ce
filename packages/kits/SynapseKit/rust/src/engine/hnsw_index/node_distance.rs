//! `HNSWIndex`: node vectors, the cosine distance to a node and the truncation order.

use super::*;

impl HNSWIndex {
    // MARK: - Distance computation

    /// Float dimensionality derived from the stride.
    fn dim(&self) -> usize {
        self.vector_stride.unwrap_or(0) / 4
    }

    /// The flat float slice holding node `idx`'s vector.
    pub(super) fn node_vector(&self, idx: usize) -> &[f32] {
        let d = self.dim();
        &self.vectors[idx * d..(idx + 1) * d]
    }

    /// Cosine distance between a probe and node `node_idx`, given the probe's
    /// norm (`vector_norm(probe)`, computed once by the caller per probe).
    ///
    /// cosine distance = 1 − dot / (‖probe‖ × ‖node‖). Range [0, 2]; 0 =
    /// identical direction. Returns 1.0 for zero-norm vectors and for nodes
    /// with no usable vector (safe maximum-distance fallback).
    ///
    /// BIT-IDENTITY: both norms are the stored results of `vector_norm`, whose
    /// sum of squares runs in index order — the order a per-call recomputation
    /// would use — and the dot product is a plain index-order f32 sum. Rust
    /// never reassociates or contracts f32 arithmetic, so this returns exactly
    /// the bits of the one-pass dot/norm/norm formula. The unit test
    /// `stored_norm_distance_is_bit_identical_to_recomputed` pins it.
    pub(super) fn cosine_distance_to_node(&self, probe: &[f32], probe_norm: f32, node_idx: usize) -> f32 {
        let d = self.dim();
        let node_norm = self.norms[node_idx];
        if d == 0 || probe.len() != d || node_norm == NO_VECTOR_NORM {
            return 1.0;
        }
        let b = self.node_vector(node_idx);
        let mut dot = 0.0_f32;
        for i in 0..d {
            dot += probe[i] * b[i];
        }
        let denom = probe_norm * node_norm;
        if denom == 0.0 {
            return 1.0;
        }
        let sim = (dot / denom).clamp(-1.0, 1.0);
        1.0 - sim
    }

    // MARK: - Truncation total order

    /// Total order used wherever a candidate list is CUT to a neighbour cap
    /// during graph construction: (dist ASC, vec_hash ASC, item_id ASC).
    ///
    /// This is the universal tie-break key (SPEC B-13b): a raw index-order
    /// cut at the cap boundary would break ties by internal node index —
    /// i.e. by arrival order — making the wired topology depend on which of
    /// two equidistant nodes happened to be inserted first. The content hash
    /// makes the cut identical across independent builds of the same content;
    /// item_id remains the final backstop for byte-identical vectors, which
    /// are interchangeable for every ordering consumer. An incomparable
    /// distance (NaN) falls straight to the tie key.
    pub(super) fn truncation_cmp(&self, a: &(f32, i32), b: &(f32, i32)) -> std::cmp::Ordering {
        match a.0.partial_cmp(&b.0) {
            Some(std::cmp::Ordering::Equal) | None => {
                let na = &self.nodes[a.1 as usize];
                let nb = &self.nodes[b.1 as usize];
                na.vec_hash
                    .cmp(&nb.vec_hash)
                    .then_with(|| na.item_id.cmp(&nb.item_id))
            }
            Some(ord) => ord,
        }
    }
}
