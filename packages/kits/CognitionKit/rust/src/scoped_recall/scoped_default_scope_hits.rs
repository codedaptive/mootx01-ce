//! Scoped recall's default cue-hit count, for callers: the recipe takes it as its `scope_hits` argument.

/// Cue hits that seed the scope. Twenty is the same coarse pool the
/// connected recipe takes for its anchor grab (at least 20): wide enough
/// that a cue naming one life reaches its persona card and its most
/// distinctive cards, narrow enough that an ambiguous cue does not pull a
/// second life in whole.
pub const SCOPED_DEFAULT_SCOPE_HITS: usize = 20;
