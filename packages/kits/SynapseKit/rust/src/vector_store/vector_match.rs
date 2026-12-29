//! `VectorMatch`: one `find_nearest` result. Its `Eq` and ordering are in
//! `vector_match_eq.rs`, `vector_match_ord.rs` and `vector_match_partial_ord.rs`.

/// Result of a `VectorStore::find_nearest` call.
#[derive(Debug, Clone, PartialEq)]
pub struct VectorMatch {
    /// Owning item id.
    pub item_id: String,
    /// Hamming distance over the 256-bit engram. Range 0..=256.
    pub distance: i32,
    pub model_id: String,
    /// Shadow-swap generation this result came from. Matches the serving
    /// generation for the result's model at the time the query was answered.
    /// Every VectorMatch construction site sets this (SPEC B-16).
    pub generation: i64,
    /// Metric-native similarity in [0,1] when the producing metric is not
    /// Hamming (Jaccard); None for Hamming matches. `distance` remains the
    /// ordering key in both cases.
    pub score: Option<f64>,
}
