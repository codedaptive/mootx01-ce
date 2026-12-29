/// The ordered steps of the two-phase handover (the
/// eight-step contract). `rawValue` order IS the legal order.
public enum HandoverStep: Int, Sendable, Equatable, CaseIterable {
    /// Nothing has happened yet.
    case idle = 0
    /// 1 — target installed disabled.
    case targetPrepared = 1
    /// 2 — source authenticated.
    case sourceAuthenticated = 2
    /// 3 — source stopped writes, drained, checkpointed, closed the estate,
    /// and generations were incremented.
    case estateClosed = 3
    /// 4 — the MACed single-use lease was issued.
    case leaseIssued = 4
    /// 5 — source process exit and lock release verified.
    case sourceExited = 5
    /// 6 — target consumed the lease, locked, opened, bound, and published.
    case targetReady = 6
    /// 7 — the injected installer removed the source.
    case sourceRemoved = 7
    /// 8a — failure path: compatible rollback performed.
    case rolledBack = 8
    /// 8b — failure path: no compatible rollback; operator recovery required.
    case recoveryRequired = 9
}
