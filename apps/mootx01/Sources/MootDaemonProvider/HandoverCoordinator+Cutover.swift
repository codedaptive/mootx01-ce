extension HandoverCoordinator {

    /// Step 5 — verify source exit AND lock release through the injected
    /// process authority. Assumption is not verification: a still-running
    /// source refuses and the machine does not advance.
    public func verifySourceExit() async throws {
        try gate(.sourceExited)
        try await process.verifySourceExited()
        try await process.verifyLockReleased()
        step = .sourceExited
    }

    /// Step 6 — the target consumes the lease atomically and activates:
    /// `activateTarget` performs lock → same-estate open → bind →
    /// authenticate → publish and returns only on full readiness.
    public func consumeAndStartTarget(
        activateTarget: @Sendable () async throws -> Void
    ) async throws {
        try gate(.targetReady)
        try await activateTarget()
        step = .targetReady
    }

    /// Step 7 — only after target readiness may the injected installer remove
    /// the source.
    public func removeSource() async throws {
        try gate(.sourceRemoved)
        try await installer.removeSource()
        step = .sourceRemoved
    }

    /// Step 8 — failure handling from any in-flight position: invoke the
    /// injected rollback when a compatible source configuration still exists,
    /// else land in `recoveryRequired` and STOP (no rollback callback — a
    /// rollback across an unsupported schema/auth downgrade is the one thing
    /// worse than a stalled handover).
    public func fail(compatibleRollbackAvailable: Bool) async throws -> HandoverFailureDisposition {
        switch step {
        case .idle, .sourceRemoved, .rolledBack, .recoveryRequired:
            // Nothing in flight to fail, or already terminal.
            throw DaemonProviderError.handoverSequenceViolation(
                expected: nextLegalStep, requested: .rolledBack
            )
        default:
            break
        }
        if compatibleRollbackAvailable {
            try await installer.rollbackToSource()
            step = .rolledBack
            return .rolledBack
        }
        step = .recoveryRequired
        return .recoveryRequired
    }
}
