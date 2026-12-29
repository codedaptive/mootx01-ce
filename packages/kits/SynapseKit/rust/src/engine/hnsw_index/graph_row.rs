//! `GraphRow`: one node at one layer, as the `hnsw_graph` table stores it.

use super::*;

// MARK: - Persistence row type

/// Row-oriented view of one node at one layer for `hnsw_graph` SQLite persistence.
///
/// Used by `HNSWIndex::graph_rows()` to serialise the in-memory graph and by
/// `HNSWIndex::load_from_graph_rows()` to deserialise rows back. One row covers
/// exactly one (node, layer) pair. The schema is PK=(model_id, node_idx, layer);
/// `model_id` is provided by the caller at the VectorStore layer (it is the
/// partition key, not stored per-row inside HNSWIndex).
///
/// `neighbours_blob`: packed little-endian i32 array — 4 bytes per neighbour,
/// length = `neighbours_blob.len() / 4`. Compact (tombstone-free) indices.
pub struct GraphRow {
    /// Compact ordinal index of this node within the persisted graph (0-based).
    /// Assigned at serialisation time; contiguous over live nodes only.
    pub node_idx: i32,
    /// item_id of the vector stored at this node; matches `vectors.item_id`.
    pub node_id: String,
    /// Which HNSW layer this row covers. Layer 0 is the base (densest) layer.
    pub layer: usize,
    /// Packed little-endian i32 neighbour node indices at this layer.
    pub neighbours_blob: Vec<u8>,
    /// Shadow-swap generation this graph row belongs to. Matches the
    /// `hnsw_graph.generation` column (v6). Rows whose generation ≠ the
    /// store's current serving generation are ignored at load time.
    pub generation: i64,
}

impl GraphRow {
    /// Decode `neighbours_blob` to a `Vec<i32>` of compact node indices.
    ///
    /// The BLOB is UNTRUSTED persisted input: the decoded
    /// count is capped at `HNSW_M0` — the maximum fan-out any layer can
    /// legitimately persist (layer 0 caps at M0; layers ≥ 1 cap at M < M0) —
    /// so a crafted oversized BLOB cannot drive the allocation size. Trailing
    /// bytes beyond the last whole i32 are ignored (integer division).
    pub fn decode_neighbours(&self) -> Vec<i32> {
        let count = (self.neighbours_blob.len() / 4).min(HNSW_M0);
        (0..count)
            .map(|i| {
                let base = i * 4;
                i32::from_le_bytes([
                    self.neighbours_blob[base],
                    self.neighbours_blob[base + 1],
                    self.neighbours_blob[base + 2],
                    self.neighbours_blob[base + 3],
                ])
            })
            .collect()
    }
}
