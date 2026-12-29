// reduction_signals/reduction_signal.rs
//
// The `ReductionSignal` enum.

/// A named precise-reduction signal component. Each variant is a pure
/// per-candidate scorer in `[0, 1]`; `mmr` and `assembly` are set-level and
/// handled by the composition fold, not by `reduction_score`.
///
/// The raw string forms are the serialization-stable signal names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReductionSignal {
    /// Content-word match (`query_precision`).
    Text,
    /// Vector closeness from integer Hamming distance: `(256 - distance) / 256`.
    Hamming,
    /// Matrix co-occurrence signal carried from GLK (`score.co_occurrence`).
    Matrix,
    /// Lattice proximity of candidate UDC code to query UDC region.
    Lattice,
    /// Raw BM25 lane score, squashed into `[0, 1]`.
    Bm25,
    /// Raw vector lane similarity (already normalized in `[0, 1]`).
    Vector,
    /// DENSE FLOAT cosine similarity from GLK (`score.dense`), already in `[0, 1]`.
    Dense,
    /// Exact distinctive-token / numeric match rate.
    TokenExact,
    /// Temporal currency from STRUCTURE (Cluster A → 1.0, else 0.0). Body-free.
    TemporalState,
    /// Temporal currency from CONTENT markers. Needs body.
    TemporalText,
    /// Split-fact assembly (set-level expansion). Needs body.
    Assembly,
    /// Diversity re-rank (MMR, set-level).
    Mmr,
}
