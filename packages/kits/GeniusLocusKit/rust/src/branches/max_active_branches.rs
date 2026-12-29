// max_active_branches.rs — MAX_ACTIVE_BRANCHES, the active-branch quota.

/// Maximum number of simultaneously ACTIVE branches a coordinator will hold.
/// Each active branch retains a full in-memory copy of its parent's rows, so
/// an unbounded active set is a memory-exhaustion vector for any caller that
/// can trigger derivation. Terminal branches (won/merged/discarded) release
/// their rows and do not count. A disqualified branch is still `Active` (the
/// marker does not change status), so it counts until it is discarded. 64 is
/// far above any real workload — the
/// migration benchmark derives a handful of concurrent branches — while
/// bounding peak retained row-copy memory.
pub const MAX_ACTIVE_BRANCHES: usize = 64;
