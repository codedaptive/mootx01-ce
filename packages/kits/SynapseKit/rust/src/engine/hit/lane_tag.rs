//! `LaneTag`: which retrieval lane contributed a score.

/// Canonical lane-tag enum. Downstream lanes (SPLADE, ColBERT, fusion)
/// use this to identify which retrieval lane contributed a score.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LaneTag {
    /// 256-bit Hamming lane.
    BinaryDense,
    /// Float32 / int8 cosine/L2/dot lane.
    FloatDense,
    /// SPLADE sparse impact lane.
    Sparse,
    /// Late-interaction (e.g., ColBERT MaxSim) lane.
    LateInteraction,
}
