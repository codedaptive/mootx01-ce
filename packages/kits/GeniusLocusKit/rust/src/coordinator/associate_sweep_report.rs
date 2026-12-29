//! `AssociateSweepReport`: Outcome of one `associate_sweep` pass.

/// Outcome of one `associate_sweep` pass.
///
/// Fields use `usize` for non-negative counts, consistent with
/// `ContradictionHuntReport`.
///
/// - `probed`: number of item IDs sampled from the VectorStore (the probe set).
/// - `candidate_pairs`: unique proximity pairs found by the two-lane kNN scan
///   before the settled-set filter (within-pass dedup only).
/// - `written`: pairs written as new associations this pass.
/// - `deduplicated`: pairs skipped because an active association already exists.
#[derive(Debug, Clone)]
pub struct AssociateSweepReport {
    /// Number of item IDs probed (the recency-ordered probe set).
    pub probed: usize,
    /// Unique proximity-candidate pairs found by the two-lane kNN scan.
    pub candidate_pairs: usize,
    /// Pairs written as new associations this pass.
    pub written: usize,
    /// Pairs skipped because an active (non-tombstoned) association already existed.
    pub deduplicated: usize,
    /// (probe, lane) scans whose ENTIRE ladder pool was one distance tie
    /// group (ladder rung 4): no clean cut exists,
    /// so the probe contributed zero pairs from that lane rather than a
    /// run-dependent subset. Surfaced on the dream association line.
    pub non_unique_probes: usize,
}
