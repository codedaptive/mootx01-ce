use std::collections::HashMap;

/// The parallel node arrays `compact_nodes` builds for the `/api/graph` wire,
/// plus the id→index map the compact edges resolve their endpoints through.
pub(super) struct CompactNodeArrays {
    pub(super) ids: Vec<String>,
    pub(super) community_id: Vec<i64>,
    pub(super) centrality: Vec<f64>,
    pub(super) anomaly: Vec<bool>,
    pub(super) created_ts: Vec<Option<String>>,
    /// Sparse tombstone map: string(index) → ISO-8601 ts.
    pub(super) tombstoned: HashMap<String, String>,
    /// Deduped classification-code dictionary, first-seen order.
    pub(super) codes: Vec<String>,
    /// Index into `codes` per node; `-1` means the node has no code.
    pub(super) code_index: Vec<i64>,
    /// Quantized x, y, z per node; empty unless every node has a finite position.
    pub(super) positions: Vec<i16>,
    pub(super) representatives: Vec<usize>,
    /// Node id → index in `ids`, for edge endpoint resolution.
    pub(super) id_to_idx: HashMap<String, usize>,
}
