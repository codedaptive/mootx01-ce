// dreaming_cycle/reward_source_kind.rs
//
// The `RewardSourceKind` enum.

/// Which reward signal a `RewardSource` derives reward from.
///
/// Both cases are live. `RecallTrace` is the default implicit source
/// (`RecallTraceItem.used`, C-15). `ExplicitDiaryReward` is backed by
/// `DiaryEntry.reward`, which exists on the substrate since schema v1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RewardSourceKind {
    /// Implicit relevance: `RecallTraceItem.used`. Default source (C-15).
    RecallTrace,
    /// Explicit quality: `DiaryEntry.reward`. Populated by callers that have
    /// a quality signal (user rating, model confidence, etc.). Live since
    /// LocusKit schema v1.
    ExplicitDiaryReward,
}
