// RECALL_POOL_CEILING: the union-best candidate pool's denial-of-service ceiling.

/// The unionBest candidate pool's ceiling: a DENIAL-OF-SERVICE GUARD, not a
/// ranking knob. The pool holds one slot per distinct candidate any lane
/// proposed (GENIUSLOCUSKIT_SPEC § The Ranker, Rows); this bound exists only
/// so a degenerate estate or a hostile shape cannot grow one recall's pool
/// without limit. It must never bind in normal use: with `frontier_k` clamped
/// to at most 256, the widest pool any lane set can propose is 256 (locus) +
/// 512 (`GRAPH_EXPANSION_TOTAL_CAP`) + 1000 (`LEXICAL_DEPTH`) + 1024 (Hamming,
/// 4 × frontier_k) + 1024 (fingerprint, 4 × frontier_k) + 256 per dense
/// signal: 5,864 at eight dense signals, so 65,536 leaves more than ten
/// times that. Reaching it drops the excess deterministically and logs it
/// (`recall_pool::admit_recall_pool`).
pub const RECALL_POOL_CEILING: usize = 65_536;
