//! `HNSWIndex`: planning one batch row and applying the back edges of a batch.

use super::*;

impl HNSWIndex {
    /// Stage 1 for batch row `p`: forward neighbour lists for layers
    /// 0..=level, from the frozen graph plus the batch's earlier rows.
    pub(super) fn plan_batch_row(
        &self,
        members: &[(i32, usize)],
        p: usize,
        frozen_ep: Option<i32>,
        frozen_max: usize,
    ) -> Vec<Vec<i32>> {
        let (idx, level) = members[p];
        let probe = self.node_vector(idx as usize);
        let probe_norm = self.norms[idx as usize];
        let mut cands: Vec<Vec<(f32, i32)>> = vec![Vec::new(); level + 1];

        if let Some(ep) = frozen_ep {
            // Same descent and per-layer search as `insert`, over the frozen graph.
            let mut cur_ep = ep;
            if frozen_max > level {
                for lc in ((level + 1)..=frozen_max).rev() {
                    let c = self.search_layer(probe, probe_norm, &[cur_ep], 1, lc);
                    if let Some(&(_, nearest)) = c.first() {
                        cur_ep = nearest;
                    }
                }
            }
            for lc in (0..=level.min(frozen_max)).rev() {
                let mut c =
                    self.search_layer(probe, probe_norm, &[cur_ep], HNSW_EF_CONSTRUCTION, lc);
                c.sort_by(|a, b| self.truncation_cmp(a, b));
                if let Some(&(_, nearest)) = c.first() {
                    cur_ep = nearest;
                }
                cands[lc] = c;
            }
        }

        // Earlier rows of this batch: exact candidates at every shared layer.
        for &(q_idx, q_level) in &members[..p] {
            let d = self.cosine_distance_to_node(probe, probe_norm, q_idx as usize);
            for lc in 0..=level.min(q_level) {
                cands[lc].push((d, q_idx));
            }
        }

        cands
            .into_iter()
            .enumerate()
            .map(|(lc, mut c)| {
                c.sort_by(|a, b| self.truncation_cmp(a, b));
                c.into_iter().take(layer_cap(lc)).map(|(_, i)| i).collect()
            })
            .collect()
    }

    /// Stage 3 for one (target, layer): the target's new list after applying
    /// `group`'s back-edge proposals in order, or None when the target takes
    /// no back-edges at that layer. Same append-or-shrink rule as `insert`.
    pub(super) fn apply_back_edges(&self, group: &[(i32, usize, i32)]) -> Option<Vec<i32>> {
        let (target, lc, _) = group[0];
        let t = target as usize;
        if t >= self.nodes.len() || self.nodes[t].tombstoned || lc >= self.nodes[t].neighbours.len() {
            return None;
        }
        let cap = layer_cap(lc);
        let t_vec = self.node_vector(t);
        let t_norm = self.norms[t];
        let mut list = self.nodes[t].neighbours[lc].clone();
        for &(_, _, new_idx) in group {
            if list.len() < cap {
                list.push(new_idx);
            } else {
                let mut conns: Vec<(f32, i32)> = list
                    .iter()
                    .filter_map(|&cidx| {
                        let ci = cidx as usize;
                        if ci >= self.nodes.len() || self.nodes[ci].tombstoned {
                            return None;
                        }
                        Some((self.cosine_distance_to_node(t_vec, t_norm, ci), cidx))
                    })
                    .collect();
                conns.push((self.cosine_distance_to_node(t_vec, t_norm, new_idx as usize), new_idx));
                conns.sort_by(|a, b| self.truncation_cmp(a, b));
                list = conns.into_iter().take(cap).map(|(_, i)| i).collect();
            }
        }
        Some(list)
    }
}
