// IDS_PER_QUERY: the ids one keyed checkpoint query binds.

/// Keeps each query under SQLite's bound-variable limit: the keyed predicate
/// binds each id twice (stream-qualified key and legacy bare id), so one query
/// carries at most 450 ids = 900 variables.
pub(super) const IDS_PER_QUERY: usize = 450;
