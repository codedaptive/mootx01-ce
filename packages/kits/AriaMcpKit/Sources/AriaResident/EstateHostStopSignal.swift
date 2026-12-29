// EstateHostStopSignal.swift
//
// The stop bookkeeping one `EstateHost` shares with its worker loops.
//
// Modelled on NeuronKit's `GovernorStopRegistry`: a one-way flag and the Tasks
// that are currently sleeping, behind one Mutex. Stop cancels only the SLEEP of
// a worker, never the worker itself. A claim (one bounded duty batch) that is
// already running is never cancelled; the loop notices the latched flag at the
// top of its next iteration and leaves. That is the whole difference between
// "stop between claims" and "cancel", and the tests pin it.

import Synchronization

/// Shared stop state for one `EstateHost`. Internal: the host is the only owner.
final class EstateHostStopSignal: Sendable {

    private struct State {
        /// Set once by `stop()` and never cleared. A stopped host stays stopped.
        var stopped = false
        /// Monotonic id handed to each sleep so it can remove itself when it ends.
        var nextSleepID = 0
        /// The Tasks that are sleeping now, keyed by sleep id. `stop()` cancels
        /// exactly these.
        var sleepers: [Int: Task<Void, Never>] = [:]
    }

    private let state = Mutex(State())

    /// True once `stop()` has run.
    var isStopped: Bool {
        state.withLock { $0.stopped }
    }

    /// Latches the one-way flag and wakes every sleeping worker. Idempotent and
    /// non-blocking: it takes the lock briefly and never waits for a worker.
    func stop() {
        let sleepers: [Task<Void, Never>] = state.withLock { s in
            s.stopped = true
            return Array(s.sleepers.values)
        }
        // Cancelled outside the lock: cancellation handlers can run at once.
        for sleeper in sleepers { sleeper.cancel() }
    }

    /// Sleeps for `duration`. Returns early when `stop()` runs or when the
    /// calling Task is cancelled; returns at once when stop already ran.
    ///
    /// The flag check and the registration of the sleeper happen under one lock,
    /// so a sleep either registers before `stop()` (and `stop()` cancels it) or
    /// is refused after it. A sleep can never outlive a stop.
    func sleep(for duration: Duration) async {
        let registered: (id: Int, task: Task<Void, Never>)? = state.withLock { s in
            guard !s.stopped else { return nil }
            let id = s.nextSleepID
            s.nextSleepID += 1
            // A cancelled sleep is an ended wait, not an error.
            let task = Task<Void, Never> {
                do { try await Task.sleep(for: duration) } catch { /* stop or caller cancelled */ }
            }
            s.sleepers[id] = task
            return (id, task)
        }
        guard let registered else { return }
        // Cancelling the caller (process shutdown) must also end the sleep.
        await withTaskCancellationHandler {
            await registered.task.value
        } onCancel: {
            registered.task.cancel()
        }
        state.withLock { s in
            _ = s.sleepers.removeValue(forKey: registered.id)
        }
    }
}
