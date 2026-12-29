// StatsStoreAdmissionGate.swift
//
// StatsStoreAdmissionGate: one StatsStore's lifecycle state and the count of
// calls it has admitted, so close() can wait for them before closing storage.

import Synchronization

/// Admits `StatsStore` calls by lifecycle state and counts the admitted calls
/// still running.
///
/// Lifecycle: created -> opened -> closed; closed is terminal. `open()` is
/// admitted unless closed; I/O is admitted only when opened. `close()` marks
/// the gate closed, so nothing new is admitted, and returns once every
/// admitted call has called `release()`.
final class StatsStoreAdmissionGate: Sendable {

    /// The three lifecycle states of one `StatsStore` instance.
    private enum LifecycleState: Sendable {
        /// Constructed; `open()` has not yet succeeded. I/O is refused.
        case created
        /// `open()` succeeded and `close()` has not been called. I/O is allowed.
        case opened
        /// `close()` was called. Terminal: I/O and `open()` are refused.
        case closed
    }

    private struct State {
        var lifecycle = LifecycleState.created
        /// Admitted calls that have not yet released.
        var inFlight = 0
        /// `close()` calls waiting for `inFlight` to reach 0.
        var closeWaiters: [CheckedContinuation<Void, Never>] = []
    }

    private let state = Mutex(State())

    /// Admit one I/O call. `true` (and counted) only when opened; the caller
    /// then calls `release()` once when the call ends.
    func admitIO() -> Bool {
        state.withLock { s in
            guard s.lifecycle == .opened else { return false }
            s.inFlight += 1
            return true
        }
    }

    /// Admit one `open()`. `true` (and counted) unless closed; the caller
    /// then calls `release()` once when `open()` ends.
    func admitOpen() -> Bool {
        state.withLock { s in
            guard s.lifecycle != .closed else { return false }
            s.inFlight += 1
            return true
        }
    }

    /// End one admitted call. The last one to end after `close()` started
    /// resumes every waiting `close()`.
    func release() {
        let waiters = state.withLock { s in
            s.inFlight -= 1
            guard s.inFlight == 0, s.lifecycle == .closed else { return [CheckedContinuation<Void, Never>]() }
            let taken = s.closeWaiters
            s.closeWaiters.removeAll()
            return taken
        }
        // Resumed outside the lock: a resumed close() may run at once.
        for waiter in waiters { waiter.resume() }
    }

    /// Move created to opened. A closed gate stays closed, so a `close()`
    /// that ran while `open()` was in flight is not undone.
    func markOpened() {
        state.withLock { s in
            if s.lifecycle == .created { s.lifecycle = .opened }
        }
    }

    /// Mark the gate closed from any state, then wait until every admitted
    /// call has released. Idempotent; concurrent calls all wait.
    func close() async {
        await withCheckedContinuation { (continuation: CheckedContinuation<Void, Never>) in
            // The waiter is registered in the same locked section that reads
            // inFlight, so a release() between the read and the append cannot
            // be missed.
            let mustWait = state.withLock { s in
                s.lifecycle = .closed
                guard s.inFlight > 0 else { return false }
                s.closeWaiters.append(continuation)
                return true
            }
            if !mustWait { continuation.resume() }
        }
    }
}
