// EVIDENCE_BUCKETS: the Evidence formula's rank buckets.

/// The rank buckets of the `Evidence` formula, inclusive 1-based rank
/// bounds; a rank past the last is bucket `EVIDENCE_UNRANKED_BUCKET − 1`, an
/// unranked row (rank 0) is `EVIDENCE_UNRANKED_BUCKET`.
pub const EVIDENCE_BUCKETS: [(usize, usize); 6] = [(1, 1), (2, 3), (4, 5), (6, 10), (11, 20), (21, 50)];
