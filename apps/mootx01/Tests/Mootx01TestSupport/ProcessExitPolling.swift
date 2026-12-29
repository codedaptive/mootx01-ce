import Foundation

public extension Process {
    /// Blocks until the launched child has exited. Call only after `run()` succeeded.
    ///
    /// Reads the exit from `isRunning`, not `waitUntilExit`: for a Process launched on another thread,
    /// Foundation can signal completion through the launching thread's run loop, so `waitUntilExit` on a
    /// Swift-concurrency pool thread can spin forever. `isRunning` turns false only after Foundation has
    /// reaped the child and stored its termination status. 10 ms is the poll interval, not a deadline:
    /// the wait has no bound.
    func waitForExitByPollingIsRunning() {
        while isRunning { usleep(10_000) }
    }
}
