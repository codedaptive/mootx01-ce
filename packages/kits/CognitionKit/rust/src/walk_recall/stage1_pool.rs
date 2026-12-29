//! The walk-recall ladder's Stage 1 pool: `run` passes at least this many as shaped recall's limit.

/// Stage 1 candidate pool. 20 is the cascade study recommendation: large enough
/// for typical personal estates, small enough to stay cheap. Stage 2 uses
/// precise_recall's default pool (30).
pub const STAGE1_POOL: usize = 20;
