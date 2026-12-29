// GovernorStopRegistry.swift
//
// Lock-protected stop bookkeeping for AutonomicGovernor.
//
// The governor is an actor, but its stop entry point (`requestStop()`) must be
// callable from any thread without awaiting, and its duty Tasks run outside the
// actor. This type owns the state both sides share: the one-way stop flag, the
// duty Tasks that have been spawned and not yet finished, and the inter-tick
// sleep Task that `requestStop()` cancels so the run loop wakes at once.
//
// Every field sits behind one Mutex. A duty spawn and a stop cannot interleave:
// a spawn either lands before the flag is set, in which case stop() joins it,
// or it is refused after the flag is set, in which case no duty starts.

import Synchronization

/// Shared stop state for one `AutonomicGovernor`. Internal: the governor is the
/// only consumer, and its public surface is `requestStop()`, `isStopRequested`,
/// `inFlightDutyCount`, and `stop()`.
final class GovernorStopRegistry: Sendable {

    private struct State {
        /// Set once by `requestStop()` and never cleared. A stopped governor
        /// stays stopped; a new governor is constructed for a new run.
        var stopRequested = false
        /// Monotonic id handed to each duty so it can remove itself on finish.
        var nextDutyID = 0
        /// Duty Tasks spawned and not yet finished, keyed by duty id. Its count
        /// is the in-flight duty count.
        var duties: [Int: Task<Void, Never>] = [:]
        /// The Task that is currently sleeping between ticks, if any.
        var sleeper: Task<Void, Never>? = nil
    }

    private let state = Mutex(State())

    /// True once `requestStop()` has run.
    var isStopRequested: Bool {
        state.withLock { $0.stopRequested }
    }

    /// Number of duty Tasks spawned and not yet finished.
    var inFlightCount: Int {
        state.withLock { $0.duties.count }
    }

    /// Sets the one-way stop flag and cancels the inter-tick sleep. Idempotent
    /// and non-blocking: it takes the lock briefly and never waits for a duty.
    func requestStop() {
        let sleeper: Task<Void, Never>? = state.withLock { s in
            s.stopRequested = true
            return s.sleeper
        }
        sleeper?.cancel()
    }

    /// Starts `body` as a tracked duty Task unless stop has been requested.
    ///
    /// The check and the spawn happen under one lock, so no duty can start after
    /// `requestStop()` has returned. The body runs on a nonisolated Task and
    /// removes itself from the registry when it finishes, whether or not it
    /// threw; duty bodies handle their own errors.
    ///
    /// - Returns: `true` when the duty was started, `false` when stop refused it.
    @discardableResult
    func spawnDuty(_ body: @escaping @Sendable () async -> Void) -> Bool {
        state.withLock { s in
            guard !s.stopRequested else { return false }
            let id = s.nextDutyID
            s.nextDutyID += 1
            let registry = self
            // Created under the lock. The Task cannot finish before its entry is
            // stored: finishDuty(_:) takes the same lock and waits for this
            // closure to exit.
            let task = Task {
                await body()
                registry.finishDuty(id)
            }
            s.duties[id] = task
            return true
        }
    }

    /// Removes a finished duty from the in-flight set.
    private func finishDuty(_ id: Int) {
        state.withLock { s in
            _ = s.duties.removeValue(forKey: id)
        }
    }

    /// Waits for every duty that is in flight now, and for any that appear while
    /// waiting. After stop no new duty starts, so this terminates.
    func joinDuties() async {
        while true {
            let pending = state.withLock { Array($0.duties.values) }
            if pending.isEmpty { return }
            for task in pending {
                await task.value
            }
        }
    }

    /// Sleeps for `nanoseconds` between ticks. Returns early when stop is
    /// requested or the calling Task is cancelled.
    ///
    /// Stop cancels the sleeper Task stored here, so the wait ends at once rather
    /// than after the full base tick. If stop was already requested, the sleep is
    /// skipped entirely.
    func sleepBetweenTicks(nanoseconds: UInt64) async {
        let sleeper: Task<Void, Never>? = state.withLock { s in
            guard !s.stopRequested else { return nil }
            let task = Task {
                do { try await Task.sleep(nanoseconds: nanoseconds) }
                catch { /* cancelled by stop or by the caller: both end the wait */ }
            }
            s.sleeper = task
            return task
        }
        guard let sleeper else { return }
        // Cancelling the caller (process shutdown) must also end the sleep.
        await withTaskCancellationHandler {
            await sleeper.value
        } onCancel: {
            sleeper.cancel()
        }
        state.withLock { s in
            s.sleeper = nil
        }
    }
}
