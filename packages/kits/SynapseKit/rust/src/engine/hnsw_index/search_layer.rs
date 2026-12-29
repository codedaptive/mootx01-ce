//! `HNSWIndex::search_layer`: the core graph traversal.

use super::*;

impl HNSWIndex {
    // MARK: - searchLayer (core graph traversal)

    /// Greedy best-first search within one HNSW layer.
    ///
    /// Implements the `SEARCH-LAYER(q, ep, ef, lc)` function from Malkov &
    /// Yashunin Algorithm 2. Returns up to `ef` nearest candidates to `probe`
    /// at layer `layer`, sorted by cosine distance ascending.
    ///
    /// For small ef (default 50–200) a sorted Vec is faster than a heap
    /// because element counts are bounded and branch prediction dominates.
    pub(super) fn search_layer(
        &self,
        probe: &[f32],
        probe_norm: f32,
        entry_pts: &[i32],
        ef: usize,
        layer: usize,
    ) -> Vec<(f32, i32)> {
        let mut visited: std::collections::HashSet<i32> =
            std::collections::HashSet::with_capacity(ef * 2);

        // `candidates`: sorted by dist ascending (nearest-first, pop from front).
        // `results`: the ef-nearest found so far, dist ascending (farthest at end).
        let mut candidates: Vec<(f32, i32)> = Vec::new();
        let mut results: Vec<(f32, i32)> = Vec::new();

        // Sorted insert into a dist-ascending Vec (binary search insertion point).
        fn insert_sorted_asc(arr: &mut Vec<(f32, i32)>, item: (f32, i32)) {
            let pos = arr.partition_point(|&(d, _)| d <= item.0);
            arr.insert(pos, item);
        }

        for &ep in entry_pts {
            let ep_i = ep as usize;
            if ep_i >= self.nodes.len() || self.nodes[ep_i].tombstoned {
                continue;
            }
            visited.insert(ep);
            let d = self.cosine_distance_to_node(probe, probe_norm, ep_i);
            insert_sorted_asc(&mut candidates, (d, ep));
            insert_sorted_asc(&mut results, (d, ep));
        }

        while !candidates.is_empty() {
            let c = candidates.remove(0);
            let f_dist = results.last().map(|&(d, _)| d).unwrap_or(f32::INFINITY);

            // Early exit: even the closest unexplored candidate is farther than
            // the farthest result we already have. Greedy exploration is complete.
            if c.0 > f_dist {
                break;
            }

            let c_i = c.1 as usize;
            if c_i >= self.nodes.len() {
                continue;
            }
            let node = &self.nodes[c_i];
            if layer < node.neighbours.len() {
                for &n_idx in &node.neighbours[layer] {
                    if visited.contains(&n_idx) {
                        continue;
                    }
                    let n_i = n_idx as usize;
                    if n_i >= self.nodes.len() || self.nodes[n_i].tombstoned {
                        continue;
                    }
                    visited.insert(n_idx);
                    let nd = self.cosine_distance_to_node(probe, probe_norm, n_i);
                    let f_dist2 = results.last().map(|&(d, _)| d).unwrap_or(f32::INFINITY);
                    if nd < f_dist2 || results.len() < ef {
                        insert_sorted_asc(&mut candidates, (nd, n_idx));
                        insert_sorted_asc(&mut results, (nd, n_idx));
                        if results.len() > ef {
                            results.pop();
                        }
                    }
                }
            }
        }

        results
    }
}
