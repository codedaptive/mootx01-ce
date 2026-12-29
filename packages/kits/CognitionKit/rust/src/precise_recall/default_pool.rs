//! Precise recall's default coarse pool size.

/// Default coarse candidate pool size. Generous enough that the true target is
/// in the pool (recall), bounded so the re-rank stays cheap.
pub const DEFAULT_POOL: usize = 30;
