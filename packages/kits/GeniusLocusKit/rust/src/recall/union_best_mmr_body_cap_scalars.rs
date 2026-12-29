// UnionBest step 9.5: the per-body scalar cap of the MMR shingler.

/// Scalars of one body the step 9.5 shingler reads at most. A body longer
/// than the cap is shingled over its first 4,096 scalars: the character-3-gram
/// Jaccard the MMR penalises near-duplicates with is a measure of the
/// opening of the body, which is where a near-duplicate declares itself, and
/// a set of at most 4,094 3-grams bounds every pairwise intersection in
/// step 10.
pub const UNION_BEST_MMR_BODY_CAP_SCALARS: usize = 4_096;
