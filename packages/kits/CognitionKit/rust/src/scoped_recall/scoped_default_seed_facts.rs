//! Scoped recall's default seed-fact count, for callers: the recipe takes it as its `seed_facts` argument.

/// Seed facts taken from EACH of the two fact reads (vector nearest, then
/// BM25), before deduplication. Ten per read keeps the fact fan-out a small
/// multiple of the cue hits: a cue naming one life reaches that life's
/// facts, not every fact sharing a common word.
pub const SCOPED_DEFAULT_SEED_FACTS: usize = 10;
