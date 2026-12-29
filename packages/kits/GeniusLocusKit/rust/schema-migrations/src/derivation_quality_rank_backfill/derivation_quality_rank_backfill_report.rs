//! What one quality-rank backfill pass did.

/// What one backfill pass did. Every acceptance pointer is counted exactly
/// once.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DerivationQualityRankBackfillReport {
    /// Acceptance pointers read.
    pub examined: usize,
    /// Accepted results given their pointer's rank.
    pub backfilled: usize,
    /// Accepted results that already carried it; left unchanged.
    pub current: usize,
    /// Pointers whose result row is gone (a discard or retraction that
    /// arrived by sync); nothing to write, and the receiver restores the work
    /// key from its survivors.
    pub missing: usize,
}
