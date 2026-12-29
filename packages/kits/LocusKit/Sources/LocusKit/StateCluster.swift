import Foundation
import SubstrateTypes

// MARK: - StateCluster

/// State-cluster membership filter. Coarser than `State`; used when the
/// caller cares about the cluster, not the exact state value. Per spec § 6.1.
public enum StateCluster: Sendable {
    /// The "know now" cluster (Cluster A): declared raws 0 (active), 1 (pending),
    /// 2 (contested) and 3 (accepted). An undeclared raw in 4–15 is in no
    /// cluster and matches none.
    case knowNow
    /// The "knew past" cluster (Cluster B): declared raws 16 (superseded),
    /// 17 (decayed), 18 (withdrawn) and 19 (expired). An undeclared raw in
    /// 20–31 matches none.
    case knewPast
    /// The terminal cluster (Cluster C): declared raw 32 (rejected). Tombstone
    /// 33 is excluded by the tombstone guard before any filter runs, so it
    /// never matches. An undeclared raw in 34–47 matches none.
    case terminal
}
