//! `locus_rank_score`: The locus lane's rank-normalised score: `(frontier_k - rank) / frontier_k`,
//! so rank 0 scores 1.0 and each later rank steps down by `1 / frontier_k`.

/// The locus lane's rank-normalised score: `(frontier_k - rank) / frontier_k`,
/// so rank 0 scores 1.0 and each later rank steps down by `1 / frontier_k`.
///
/// This is the one definition of the locus ramp. The union-best fetch
/// (`recall_fetch/run.rs`) and the Hybrid locus lane
/// (`recall_scored_multi_lane`) both call it. The divisor is the
/// frontier size, never the number of rows actually admitted: a slice shorter
/// than `frontier_k` keeps the same per-rank step as a full one, so the ramp is
/// a property of the plan, not of the estate's size. `rank` is always below
/// `frontier_k` (rows are capped to `frontier_k` after the stable sort); the
/// saturating subtraction and `max(1)` keep the function total.
pub(crate) fn locus_rank_score(rank: usize, frontier_k: usize) -> f32 {
    frontier_k.saturating_sub(rank) as f32 / frontier_k.max(1) as f32
}
