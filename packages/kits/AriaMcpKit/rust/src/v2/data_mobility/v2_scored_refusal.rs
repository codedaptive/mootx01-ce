//! `V2ScoredRefusal`: why a learned-scorer `moot_reclassify_fdc` call was
//! refused before anything was applied.

/// A refused learned-scorer call. Each case answers with Swift's code and
/// message (`AriaV2LatticeScorer.swift`), never retryable: the same call is
/// refused again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum V2ScoredRefusal {
    /// A dry run carried selections, which it would ignore.
    DryRunSelections,
    /// An apply named one source under two selections; the reply joins its
    /// changes to the selections by source id alone.
    DuplicateSource,
    /// An apply selected a source outside the caller's visible review set.
    InvalidSelection,
    /// The review limit is above the scorer's 500.
    InvalidLimit,
}
