import Foundation

extension ModeSessionState {
    // MARK: - Coaching trigger

    /// Returns true when the current call count is an exact multiple of
    /// `coachingCallsX`. Returns false when `coachingCallsX` is 0 (off).
    ///
    /// Must be called AFTER `recordCall` so `totalCallCount` reflects the current call.
    public func shouldCoach() -> Bool {
        guard coachingCallsX > 0 else { return false }
        return totalCallCount % coachingCallsX == 0
    }

    // MARK: - Snapshot

    /// Return an immutable snapshot for deterministic block rendering by `PeriodicCoach`.
    public var snapshot: CoachingSnapshot {
        CoachingSnapshot(
            totalCalls: totalCallCount,
            toolCounts: toolCallCounts,
            bigramCounts: bigramCounts,
            modeAttributionCounts: modeAttributionCounts
        )
    }
}
