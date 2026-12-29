// UnionBest step 9.5: the per-query scalar budget of the MMR shingler.

/// Aggregate scalars the step 9.5 shingler reads per query across the whole
/// candidate view. The budget is split evenly: every body is shingled over
/// the same prefix length, `min(cap, budget / bodies)`, so the shingle
/// memory and the step 10 work (picks × the shingled scalars) are a
/// constant of the build, not of the estate. An even split keeps one
/// similarity measure for the whole pool. A body without a set in a pool of
/// bodies with sets would fall to the sourceMask proxy, which reads a
/// same-lane neighbour as an exact duplicate and a cross-lane neighbour as
/// unrelated, and the MMR then drops the lane's real hits for the
/// unrelated-looking ones; a shorter prefix on every body keeps the
/// comparison symmetric. One million scalars is 244 full-cap bodies, or
/// about 600 scalars each across the widest fused pool the lanes can
/// supply (the lexical, locus and fingerprint lanes at the 256 frontier
/// ceiling plus the 4x over-fetched dense lanes).
pub const UNION_BEST_MMR_SHINGLE_BUDGET_SCALARS: usize = 1_000_000;
