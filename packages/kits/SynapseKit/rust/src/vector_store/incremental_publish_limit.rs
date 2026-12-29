//! `INCREMENTAL_PUBLISH_LIMIT`: the largest drain burst published incrementally.

/// Small drain bursts update the resident indexes directly instead of
/// rebuilding the whole estate snapshot.
pub(super) const INCREMENTAL_PUBLISH_LIMIT: usize = 256;
