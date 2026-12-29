/// The handover coordinator's externally observable phase.
public enum HandoverObservation: String, Sendable, Equatable {
    case none
    /// Target installed disabled; source authenticated and quiescing.
    case preparing
    /// Source checkpointed, closed, and issued the lease.
    case leaseIssued = "lease-issued"
    /// Source PID gone and lock released; target may start.
    case sourceExitedLockReleased = "source-exited-lock-released"
    /// Target failed after the source stopped.
    case targetFailedAfterSourceStopped = "target-failed-after-source-stopped"
}
