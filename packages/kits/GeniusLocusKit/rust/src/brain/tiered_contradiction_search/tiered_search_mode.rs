// `TieredSearchMode`: which question a tiered report answers.

use super::ContradictionTier;

/// Which question a report answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TieredSearchMode {
    /// One lane ran; its section is the whole answer. No cross-tier
    /// dedup was applied.
    Single(ContradictionTier),
    /// All three lanes ran; sections were assembled with
    /// promote-to-highest-tier dedup and over-fetch backfill.
    Synthesis,
}
