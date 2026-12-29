#if os(macOS)
import Darwin
import Foundation

/// Ending the child: a graceful stop or a kill, then a reap bounded by the
/// child's reap deadline.
extension MootAIProcess {
    @discardableResult
    func stop(graceful: Bool) -> Bool {
        lock.lock()
        guard !stopped else { lock.unlock(); return hasExited }
        stopped = true
        lock.unlock()
        return Self.end(process, closeStdin: { [writes, stdin] in writes.async { try? stdin.close() } },
                        graceful: graceful, graceSeconds: graceSeconds, reapObservation: reapObservation)
    }

    @discardableResult
    static func end(_ process: Process, closeStdin: () -> Void, graceful: Bool, graceSeconds: TimeInterval,
                    reapObservation: @Sendable (Process) -> Bool = { $0.isRunning }) -> Bool {
        closeStdin()
        guard process.isRunning else { return true }
        if graceful {
            let deadline = ContinuousClock.now.advanced(by: .seconds(graceSeconds))
            while process.isRunning && ContinuousClock.now < deadline { usleep(10_000) }
        }
        if process.isRunning { Darwin.kill(process.processIdentifier, SIGKILL) }
        return awaitExit(process, within: graceSeconds, reapObservation: reapObservation)
    }

    /// Wait up to `seconds` (on a monotonic clock) for `process`, already
    /// ending, to be reaped; true when `reapObservation` reports it no longer
    /// running, false at the deadline. Polls the observation (by default
    /// `isRunning`) instead of calling `waitUntilExit`, which sleeps in the
    /// calling thread's run loop until a wake-up that can be lost on a Swift
    /// concurrency thread: measured, a test process slept there for good with
    /// its child already reaped. The termination fields are readable only after
    /// a true return. The deadline bounds the wait because a killed child stuck
    /// in uninterruptible sleep stays running until the kernel frees it.
    static func awaitExit(_ process: Process, within seconds: TimeInterval,
                          reapObservation: @Sendable (Process) -> Bool = { $0.isRunning }) -> Bool {
        let deadline = ContinuousClock.now.advanced(by: .seconds(seconds))
        while reapObservation(process) {
            guard ContinuousClock.now < deadline else { return false }
            usleep(10_000)
        }
        return true
    }
}
#endif
