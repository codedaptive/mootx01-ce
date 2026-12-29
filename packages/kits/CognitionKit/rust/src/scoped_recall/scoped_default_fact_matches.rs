//! Scoped recall's default fact-match count, for callers: the recipe takes it as its `fact_matches` argument.

/// Memories taken per seed fact from `memories_for_facts_at`. Ten per fact: a
/// fact is usually stated in a handful of cards, and the question search,
/// not this read, decides which of them rank. No score floor.
pub const SCOPED_DEFAULT_FACT_MATCHES: usize = 10;
