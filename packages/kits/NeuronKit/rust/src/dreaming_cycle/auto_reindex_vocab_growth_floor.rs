// dreaming_cycle/auto_reindex_vocab_growth_floor.rs
//
// The `AUTO_REINDEX_VOCAB_GROWTH_FLOOR` constant.

/// Absolute floor on new vocabulary terms before an auto-reindex, regardless of
/// the fraction (25 terms).
/// Dominates at small vocabularies (avoids thrashing) and is the cold-start gate.
pub const AUTO_REINDEX_VOCAB_GROWTH_FLOOR: i64 = 25;
