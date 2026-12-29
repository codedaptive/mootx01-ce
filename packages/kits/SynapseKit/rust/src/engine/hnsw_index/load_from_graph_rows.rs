// Over 150 lines: one function body (load_from_graph_rows, 190 lines with its doc comment); splitting it would change logic.
//! `HNSWIndex::load_from_graph_rows`: rebuilding the graph from persisted rows.

use super::*;

impl HNSWIndex {
    /// Reconstruct the HNSW graph from persisted rows.
    ///
    /// `node_bytes` maps compact `node_idx → (item_id, float bytes)`. Nodes
    /// whose compact index is absent from `node_bytes` (their vector was
    /// deleted from the `vectors` table since the last persist) are silently
    /// skipped. `model_id` is set on every reconstructed node so `search`'s
    /// model-id filter returns results correctly.
    ///
    /// Only rows whose `generation == expected_generation` are used. Rows for a
    /// different generation are silently
    /// skipped — they belong to a retired or shadow generation. If no rows
    /// match `expected_generation`, the graph remains empty (has_graph() → false).
    /// On a successful load, `self.generation` is set to `expected_generation`.
    ///
    /// Clears any existing graph before loading.
    pub fn load_from_graph_rows(
        &mut self,
        rows: &[GraphRow],
        node_bytes: &std::collections::HashMap<i32, (String, Vec<u8>)>,
        model_id: &str,
        expected_generation: i64,
    ) {
        self.clear();
        if rows.is_empty() {
            return;
        }
        // Filter to rows whose generation matches the expected (serving) generation.
        // Rows for retired or shadow generations are silently skipped — they belong
        // to a different swap window and must not pollute the reconstructed graph.
        let filtered_rows: Vec<GraphRow> = rows
            .iter()
            .filter(|r| r.generation == expected_generation)
            .map(|r| GraphRow {
                node_idx: r.node_idx,
                node_id: r.node_id.clone(),
                layer: r.layer,
                neighbours_blob: r.neighbours_blob.clone(),
                generation: r.generation,
            })
            .collect();
        if filtered_rows.is_empty() {
            return;
        }
        // Only rows for `expected_generation` reach the phases below.
        let rows = filtered_rows.as_slice();

        // Phase 0: validate every row BEFORE any allocation is sized from row
        // data. Persisted graph rows are UNTRUSTED input:
        // `layer` drives the per-node layer-vector allocation and `node_idx`
        // is a compact array index, so a crafted row must never reach the
        // allocation phases. One invalid row rejects the WHOLE persisted
        // graph — the index stays empty (`has_graph()` → false) and the
        // caller falls back to exact scan until the next rebuild —
        // rather than reconstructing a partial topology from corrupt state.
        // `query_hnsw_graph_rows` applies the same bounds at the store layer;
        // this check also covers direct engine callers.
        for row in rows {
            let blob_len = row.neighbours_blob.len();
            if row.node_idx < 0
                || row.layer > HNSW_MAX_PERSISTED_LAYER
                || blob_len % 4 != 0
                || blob_len > HNSW_M0 * 4
            {
                return;
            }
        }

        // Phase 1: discover distinct compact node indices and per-node layer counts.
        // node_idx → number of layers to allocate for that node.
        let mut node_layer_counts: std::collections::BTreeMap<i32, usize> =
            std::collections::BTreeMap::new();
        for row in rows {
            let entry = node_layer_counts.entry(row.node_idx).or_insert(0);
            if row.layer + 1 > *entry {
                *entry = row.layer + 1;
            }
        }

        if node_layer_counts.is_empty() {
            return;
        }

        // Phase 2: infer vector stride from first available node bytes.
        let stride = match node_bytes.values().next() {
            Some((_, b)) => b.len(),
            None => return,  // no bytes at all — nothing to load
        };
        self.vector_stride = Some(stride);

        // Phase 3: allocate nodes in compact node_idx order. Nodes missing from
        // node_bytes are inserted as placeholder tombstones so neighbour index
        // references remain valid during reconstruction. Every node gets a
        // `dim`-float slot in the flat vector array; a node whose bytes do not
        // decode to exactly `dim` floats (a placeholder, or a stride mismatch)
        // gets zeros and NO_VECTOR_NORM, so it scores the 1.0 fallback.
        let dim = stride / 4;
        let sorted_idxs: Vec<i32> = node_layer_counts.keys().copied().collect();

        // compact_idx → position in self.nodes (equal when nodes are contiguous).
        let mut compact_to_pos: std::collections::HashMap<i32, usize> =
            std::collections::HashMap::with_capacity(sorted_idxs.len());

        for &cidx in &sorted_idxs {
            let pos = self.nodes.len();
            compact_to_pos.insert(cidx, pos);

            let layer_count = *node_layer_counts.get(&cidx).unwrap_or(&1);
            let empty_layers: Vec<Vec<i32>> = vec![Vec::new(); layer_count];

            if let Some((item_id, bytes)) = node_bytes.get(&cidx) {
                self.nodes.push(Node {
                    item_id: item_id.clone(),
                    model_id: model_id.to_string(),
                    vec_hash: super::super::fnv1a64(bytes),
                    neighbours: empty_layers,
                    tombstoned: false,
                });
                if bytes.len() == dim * 4 {
                    let start = self.vectors.len();
                    self.vectors.extend((0..dim).map(|i| decode_f32_le_at(bytes, i)));
                    let norm = vector_norm(&self.vectors[start..]);
                    self.norms.push(norm);
                } else {
                    self.vectors.extend(std::iter::repeat(0.0_f32).take(dim));
                    self.norms.push(NO_VECTOR_NORM);
                }
                self.node_index.insert(item_id.clone(), pos as i32);
            } else {
                // Deleted vector: placeholder tombstone preserves compact addressing.
                self.nodes.push(Node {
                    item_id: String::new(),
                    model_id: model_id.to_string(),
                    // Hash of the empty sequence — never compared (tombstones skipped).
                    vec_hash: super::super::fnv1a64(&[]),
                    neighbours: empty_layers,
                    tombstoned: true,
                });
                self.vectors.extend(std::iter::repeat(0.0_f32).take(dim));
                self.norms.push(NO_VECTOR_NORM);
            }
        }

        // Phase 4: fill neighbour lists from the persisted rows.
        // Neighbour indices in the rows are compact indices; remap via compact_to_pos.
        for row in rows {
            let pos = match compact_to_pos.get(&row.node_idx) {
                Some(&p) => p,
                None => continue,
            };
            if self.nodes[pos].tombstoned {
                continue;
            }
            if row.layer < self.nodes[pos].neighbours.len() {
                self.nodes[pos].neighbours[row.layer] = row.decode_neighbours()
                    .into_iter()
                    .filter_map(|cidx| compact_to_pos.get(&cidx).copied().map(|p| p as i32))
                    .collect();
            }
        }

        // Phase 5: elect entry point — the live node with the most layers
        // (ties: lowest position in nodes, i.e. lowest compact index).
        let mut best_pos: Option<usize> = None;
        let mut best_layers = 0usize;
        for &pos in compact_to_pos.values() {
            let node = &self.nodes[pos];
            if node.tombstoned {
                continue;
            }
            let layers = node.neighbours.len();
            if layers > best_layers {
                best_layers = layers;
                best_pos = Some(pos);
            } else if layers == best_layers && best_pos.map_or(true, |bp| pos < bp) {
                best_pos = Some(pos);
            }
        }

        if let Some(pos) = best_pos {
            self.entry_point = Some(pos as i32);
            self.max_layer = best_layers.saturating_sub(1);
        }

        // Stamp the generation AFTER the graph is successfully loaded.
        // If has_graph() is false (all nodes were deleted), the generation stays
        // at 0 — the store treats an absent graph as absent regardless.
        if self.has_graph() {
            self.generation = expected_generation;
        }
    }
}

// MARK: - Float helpers (private, file-local)

/// Decode one IEEE-754 LE float32 from a byte slice at float index `i`.
fn decode_f32_le_at(bytes: &[u8], i: usize) -> f32 {
    let base = i * 4;
    let bits = (bytes[base] as u32)
        | ((bytes[base + 1] as u32) << 8)
        | ((bytes[base + 2] as u32) << 16)
        | ((bytes[base + 3] as u32) << 24);
    f32::from_bits(bits)
}
