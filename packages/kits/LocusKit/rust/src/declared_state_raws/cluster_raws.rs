// One data table: the declared and undeclared RowState raw sets of the liveness axis.

/// Cluster A: the raws a row is currently believed under. Liveness filters
/// admit exactly these, plus the single named exceptions each reader states
/// at its own call site.
pub(crate) const CURRENTLY_BELIEVED: &[i64] = &[0, 1, 2, 3];

/// Cluster B: the raws a row knew in the past (superseded-then-decayed,
/// withdrawn, expired). Raw 16 (superseded) and raw 18 (withdrawn) are read
/// by specific sites, never by the general liveness filter.
pub(crate) const KNEW_PAST: &[i64] = &[16, 17, 18, 19];

/// Cluster C: the terminal raw. The tombstone (33) is not a member here
/// because evaluators drop it before the cluster filters run, and storage
/// readers guard it through `tombstonedAt`.
pub(crate) const TERMINAL: &[i64] = &[32];

/// Every declared raw, tombstone included. The audit gate's allowed-value
/// set for the state field is this list. [`declared_set_is_the_clusters_plus_tombstone`]
/// keeps it equal to the three clusters plus 33.
pub(crate) const DECLARED: &[i64] = &[0, 1, 2, 3, 16, 17, 18, 19, 32, 33];

/// Undeclared raws below Cluster B, 4-15. These read as `.rejected` (not
/// currently believed) but sit below the `>= 16` index term, so a retired
/// read has to name them separately.
pub(crate) const UNDECLARED_BELOW_B: &[i64] = &[4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
