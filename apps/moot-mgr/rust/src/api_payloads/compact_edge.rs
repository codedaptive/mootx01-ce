//! `CompactEdge`: one compact `/api/graph` wire edge. Its impls are in `compact_edge_edge_type_ordinal.rs` and `compact_edge_serialize.rs`.

/// Compact wire-format edge for the `/api/graph` response.
///
/// Serializes with a four-field structural prefix `[si, ti, w, et]`.
/// Explicit edges append factual second offsets from GraphPayload's shared
/// `edge_time_origin`; derived present-day inference edges remain four fields.
///
/// Edge-type ordinal mapping (matches app.js `edgeTypeNames` constant):
/// - 0 = "tunnel"      (default)
/// - 1 = "kgFact"
/// - 2 = "association"
/// - 3 = "nmf_bond"
#[derive(Debug, Clone, PartialEq)]
pub struct CompactEdge {
    /// Index of the source node in the parallel `ids` array.
    pub si: usize,
    /// Index of the target node in the parallel `ids` array.
    pub ti: usize,
    /// Raw edge weight in [0, 1].
    pub w: f64,
    /// Edge-type ordinal: 0=tunnel, 1=kgFact, 2=association, 3=nmf_bond.
    pub et: u8,
    /// Factual explicit-edge creation offset from GraphPayload.edge_time_origin.
    pub born: Option<i64>,
    /// Factual tombstone offset from GraphPayload.edge_time_origin.
    pub dead: Option<i64>,
}
