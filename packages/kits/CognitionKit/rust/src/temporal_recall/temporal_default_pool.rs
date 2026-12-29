//! Temporal recall's default coarse pool, for callers: the recipe takes the pool as its `pool` argument.

/// Default coarse pool. Wider than precise_recall's 30 because the window
/// discriminates, so the grab errs toward recall.
pub const TEMPORAL_DEFAULT_POOL: usize = 120;
