#if os(macOS)
import Foundation

/// Seams for tests, each applying to children launched after the call: the
/// graceful-exit budget, the reap observation and the launch's candidate pid.
extension MootAIModelChild {
    /// Seconds a graceful stop waits for the child to exit after its stdin
    /// closes before it kills it, for children launched after this call
    /// (default `MootAIProcess.gracefulExitSeconds`); the reap that follows the
    /// kill is given the same number of seconds. Return the applied value.
    /// A seam for tests: only finite values in 0...3600 seconds are accepted;
    /// invalid values restore the default. The one-hour ceiling keeps the
    /// Duration conversion representable and this diagnostic budget bounded.
    @discardableResult
    func setGracefulExitSeconds(_ seconds: TimeInterval) -> TimeInterval {
        guard seconds.isFinite, seconds >= 0, seconds <= 3_600 else {
            gracefulExitSeconds = MootAIProcess.gracefulExitSeconds
            return gracefulExitSeconds
        }
        gracefulExitSeconds = seconds
        return gracefulExitSeconds
    }

    /// A seam for tests, for children launched after this call: `observation`
    /// answers whether a launched child's process still counts as running (the
    /// default is `{ $0.isRunning }`). The reap after a kill, bounded by the
    /// reap deadline, and the background reap of a child past that deadline
    /// consult it instead of `Process.isRunning`; no real child survives
    /// SIGKILL, so a test holds a reap open through this seam.
    func setReapObservation(_ observation: @escaping @Sendable (Process) -> Bool) {
        reapObservation = observation
    }

    /// A seam for tests, for children launched after this call: `candidate`
    /// receives each launched child's pid and returns the pid that `launch`
    /// hands to `MootAIMemoryProbe.identity(ofChild:holdingPeersOf:)` together
    /// with this launch's own parent pipe ends. A test substitutes the pid of
    /// another live child of the same parent to prove that a process which does
    /// not hold this launch's pipe peers is never attributed to the child. The
    /// authentication call itself is the same one the shipping path makes; the
    /// default hook returns its argument.
    func setCandidateProcessID(_ candidate: @escaping @Sendable (pid_t) -> pid_t) {
        candidateProcessID = candidate
    }
}
#endif
