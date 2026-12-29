// Over 150 lines: one function body (insert, 158 lines with its doc comment); splitting it would change logic.
//! `HNSWIndex::insert`: the incremental single-row insert.

use super::*;

impl HNSWIndex {
    // MARK: - Insert

    /// Insert a float32 vector into the HNSW graph (incremental, O(log n)).
    ///
    /// If `item_id` is already present, the existing node is tombstoned and a
    /// new node is inserted (upsert behaviour: the graph holds at most one live
    /// node per item_id).
    ///
    /// A mismatched dimension (different from previously inserted vectors) logs
    /// nothing and no-ops silently — the caller is responsible for supplying
    /// dimensionally consistent vectors within one HNSWIndex.
    ///
    /// - Parameters:
    ///   - item_id: item_id from the VectorRecordKey.
    ///   - model_id: model_id from the VectorRecordKey.
    ///   - vector: float32 values. Must have the same dimensionality as all
    ///     previously inserted vectors.
    pub fn insert(&mut self, item_id: String, model_id: String, vector: Vec<f32>) {
        // Upsert: tombstone any existing node for this item_id. If that node
        // was the graph entry point, repair the entry point IMMEDIATELY —
        // before the descent below seeds from it (a tombstoned seed is
        // skipped by search_layer, which would wire the replacement with no
        // neighbours) and before either early return (an
        // unrepaired entry point suppresses all recall for the partition
        // while live_count > 0, until the next rebuild/compaction).
        if let Some(&existing_idx) = self.node_index.get(&item_id) {
            self.nodes[existing_idx as usize].tombstoned = true;
            self.repair_entry_point();
        }

        let byte_count = vector.len() * 4;

        // Dimension guard: a mismatched dim is a no-op.
        if let Some(vs) = self.vector_stride {
            if byte_count != vs {
                return;
            }
        }
        if self.vector_stride.is_none() {
            self.vector_stride = Some(byte_count);
        }

        // Pack float32 to LE bytes (VectorPayload byte order).
        let mut bytes = vec![0u8; byte_count];
        for (i, &f) in vector.iter().enumerate() {
            let bits = f.to_bits();
            bytes[i * 4]     = (bits        & 0xFF) as u8;
            bytes[i * 4 + 1] = ((bits >> 8)  & 0xFF) as u8;
            bytes[i * 4 + 2] = ((bits >> 16) & 0xFF) as u8;
            bytes[i * 4 + 3] = ((bits >> 24) & 0xFF) as u8;
        }

        let level = self.assign_level();
        let new_idx = self.nodes.len() as i32;

        // Allocate the node with `level + 1` empty neighbour layers. Its vector
        // and its norm (computed here, once) go to the flat arrays at new_idx.
        let empty_layers: Vec<Vec<i32>> = vec![Vec::new(); level + 1];
        let vec_hash = super::super::fnv1a64(&bytes);
        let probe_norm = vector_norm(&vector);
        self.nodes.push(Node {
            item_id: item_id.clone(),
            model_id,
            vec_hash,
            neighbours: empty_layers,
            tombstoned: false,
        });
        self.vectors.extend_from_slice(&vector);
        self.norms.push(probe_norm);
        self.node_index.insert(item_id, new_idx);

        let ep = match self.entry_point {
            None => {
                // First node: becomes entry point at the assigned level.
                self.entry_point = Some(new_idx);
                self.max_layer = level;
                return;
            }
            Some(ep) => ep,
        };

        let mut cur_ep = ep;
        let cur_max_layer = self.max_layer;

        // Search from the top down to `level+1` to find the best layer-`level` entry.
        if cur_max_layer > level {
            for lc in ((level + 1)..=cur_max_layer).rev() {
                let cands = self.search_layer(&vector, probe_norm, &[cur_ep], 1, lc);
                if let Some(&(_, nearest)) = cands.first() {
                    cur_ep = nearest;
                }
            }
        }

        // Wire connections at each layer from min(level, cur_max_layer) down to 0.
        let top_wire_layer = level.min(cur_max_layer);
        for lc in (0..=top_wire_layer).rev() {
            let mut cands =
                self.search_layer(&vector, probe_norm, &[cur_ep], HNSW_EF_CONSTRUCTION, lc);
            // Truncation cut at m_max: (dist, vec_hash, item_id) total order so
            // ties at the cap boundary do not fall to arrival order.
            cands.sort_by(|a, b| self.truncation_cmp(a, b));
            let m_max = if lc == 0 { HNSW_M0 } else { HNSW_M };
            let selected: Vec<(f32, i32)> = cands.into_iter().take(m_max).collect();

            self.nodes[new_idx as usize].neighbours[lc] =
                selected.iter().map(|&(_, idx)| idx).collect();

            // Add back-connections from each selected neighbour to the new node.
            for &(_, nbr_idx) in &selected {
                let n_i = nbr_idx as usize;
                if n_i >= self.nodes.len() || self.nodes[n_i].tombstoned {
                    continue;
                }
                if lc >= self.nodes[n_i].neighbours.len() {
                    continue;
                }
                let current_count = self.nodes[n_i].neighbours[lc].len();
                if current_count < m_max {
                    self.nodes[n_i].neighbours[lc].push(new_idx);
                } else {
                    // Back-edge shrink: evict the weakest neighbour to stay ≤ m_max.
                    // Compute distances from nbr_idx's position to all its current
                    // neighbours + the new node, keep the m_max nearest. The
                    // neighbour's own stored vector and norm are the probe.
                    let n_probe = self.node_vector(n_i);
                    let n_norm = self.norms[n_i];
                    let mut conns: Vec<(f32, i32)> = self.nodes[n_i].neighbours[lc]
                        .iter()
                        .filter_map(|&cidx| {
                            let ci = cidx as usize;
                            if ci >= self.nodes.len() || self.nodes[ci].tombstoned {
                                return None;
                            }
                            Some((self.cosine_distance_to_node(n_probe, n_norm, ci), cidx))
                        })
                        .collect();
                    conns.push((
                        self.cosine_distance_to_node(n_probe, n_norm, new_idx as usize),
                        new_idx,
                    ));
                    // Same truncation total order as the forward-edge cut above.
                    conns.sort_by(|a, b| self.truncation_cmp(a, b));
                    self.nodes[n_i].neighbours[lc] =
                        conns.into_iter().take(m_max).map(|(_, idx)| idx).collect();
                }
            }

            // The nearest at this layer is the entry point for the next lower layer.
            if let Some(&(_, nearest)) = selected.first() {
                cur_ep = nearest;
            }
        }

        // Promote entry point if the new node's level is higher.
        if level > cur_max_layer {
            self.entry_point = Some(new_idx);
            self.max_layer = level;
        }
    }
}
