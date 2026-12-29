// PullBoundaryCounter: counts the pull cursor boundary, for CloudKitOlderThanPurgeAtomicityTests.

/// Counts the cursor boundary the engine reports through `setWillCommitPullCursorObserver`.
actor PullBoundaryCounter {
    private(set) var count = 0

    func hit() { count += 1 }
}
