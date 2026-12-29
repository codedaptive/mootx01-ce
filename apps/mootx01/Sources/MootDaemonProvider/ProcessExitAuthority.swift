/// Process/launch supervision, injected. Verifies (never assumes) that the
/// source provider exited and its lock was released (handover step 5).
public protocol ProcessExitAuthority: Sendable {
    /// Throws unless the source PID is gone.
    func verifySourceExited() async throws
    /// Throws unless the provider lock is observably released.
    func verifyLockReleased() async throws
}
