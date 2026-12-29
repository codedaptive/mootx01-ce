/// State-cluster membership filter. Coarser than `State`; used when the
/// caller cares about the cluster, not the exact state value. Per spec
/// § 6.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateCluster {
    /// The "know now" cluster (Cluster A): declared raws 0 (Active),
    /// 1 (Pending), 2 (Contested) and 3 (Accepted). An undeclared raw in
    /// 4–15 is in no cluster and matches none.
    KnowNow,
    /// The "knew past" cluster (Cluster B): declared raws 16 (Superseded),
    /// 17 (Decayed), 18 (Withdrawn) and 19 (Expired). An undeclared raw in
    /// 20–31 matches none.
    KnewPast,
    /// The terminal cluster (Cluster C): declared raw 32 (Rejected). Tombstone
    /// 33 is excluded by the tombstone guard before any filter runs, so it
    /// never matches. An undeclared raw in 34–47 matches none.
    Terminal,
}
