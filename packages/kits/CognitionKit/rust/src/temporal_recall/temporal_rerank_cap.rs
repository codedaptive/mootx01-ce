//! Temporal recall's re-rank ceiling: the recipe affinity-folds at most this many in-window members.

/// Member re-rank ceiling. At most this many in-window members are affinity-folded.
/// Overflow keeps coarse order after the folded block, within its pad tier.
pub const TEMPORAL_RERANK_CAP: usize = 200;
