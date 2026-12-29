import ConvergenceKit

/// Whether the second lifecycle call has finished (`done` is set) or is queued behind the first at `gate`
/// within `yieldUntil`'s bound.
func waitUntilDoneOrQueued(_ done: LifecycleDoneFlag, _ gate: LifecycleGate) async -> Bool {
    await yieldUntil {
        if await done.done { return true }
        return await gate.waitingCount > 0
    }
}
