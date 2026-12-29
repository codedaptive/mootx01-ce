// ManualSleeper.swift
//
// A sleep primitive under the test's control, shared by the debouncer and
// poll-scheduler tests. Both types take an injected sleep; with this one a
// test decides when each sleep ends, so no assertion depends on how fast a
// loaded machine schedules a task. `waitUntil`, the condition wait this
// target's tests share, lives here too.

import Foundation

/// Sleep primitive under the test's control.
///
/// `sleep(_:)` records the requested duration and suspends until `releaseAll()`
/// resumes it.
///
/// By default, cancelling the sleeping task makes the sleep throw
/// CancellationError at once, as `Task.sleep` does. With
/// `ignoresCancellation: true` a cancelled sleep stays suspended until
/// released and then returns normally: this models a sleep that completed in
/// the same instant its task was cancelled, the race a debouncer's generation
/// guard exists for.
actor ManualSleeper {
    /// Every duration requested, in arrival order (cancelled sleeps included).
    private(set) var requested: [Duration] = []
    /// Sleeps still suspended, keyed by request number.
    private var pending: [Int: (duration: Duration, continuation: CheckedContinuation<Void, Error>)] = [:]
    /// Requests whose cancellation arrived before the sleep suspended.
    private var cancelledEarly: Set<Int> = []
    /// Requests already resumed or thrown; a late cancellation for one is ignored.
    private var settled: Set<Int> = []
    private var nextID = 0
    private let ignoresCancellation: Bool

    init(ignoresCancellation: Bool = false) {
        self.ignoresCancellation = ignoresCancellation
    }

    /// Durations of the sleeps still suspended.
    var pendingDurations: [Duration] { pending.values.map(\.duration) }

    /// Record `duration` and suspend until released (or, by default, cancelled).
    func sleep(_ duration: Duration) async throws {
        let id = nextID
        nextID += 1
        requested.append(duration)
        if ignoresCancellation {
            try await withCheckedThrowingContinuation { (c: CheckedContinuation<Void, Error>) in
                pending[id] = (duration, c)
            }
            return
        }
        try await withTaskCancellationHandler {
            try await withCheckedThrowingContinuation { (c: CheckedContinuation<Void, Error>) in
                if Task.isCancelled || cancelledEarly.remove(id) != nil {
                    settled.insert(id)
                    c.resume(throwing: CancellationError())
                } else {
                    pending[id] = (duration, c)
                }
            }
        } onCancel: {
            // The handler runs off the actor; hop back to resume the continuation.
            Task { await self.cancel(id) }
        }
    }

    /// Resume every suspended sleep as if its duration had elapsed.
    func releaseAll() {
        let all = pending
        pending.removeAll()
        for (id, entry) in all {
            settled.insert(id)
            entry.continuation.resume()
        }
    }

    private func cancel(_ id: Int) {
        if let entry = pending.removeValue(forKey: id) {
            settled.insert(id)
            entry.continuation.resume(throwing: CancellationError())
        } else if !settled.contains(id) {
            cancelledEarly.insert(id)
        }
    }
}

/// Check `condition` every 5 ms until it holds or the hang guard expires.
///
/// The wait ends as soon as the condition holds; the guard only turns a broken
/// scheduler into a failed expectation instead of a suspended test. Between
/// checks the waiter sleeps rather than yields: a yielding waiter is always
/// runnable, so many of them in a parallel run keep the cooperative pool busy
/// and delay the very work they wait for. Returns true if the condition was
/// satisfied; a condition error reaches the caller.
func waitUntil(
    hangGuard: Duration = .seconds(30),
    condition: @Sendable () async throws -> Bool
) async rethrows -> Bool {
    let deadline = ContinuousClock.now.advanced(by: hangGuard)
    while ContinuousClock.now < deadline {
        if try await condition() { return true }
        try? await Task.sleep(for: .milliseconds(5))
    }
    return try await condition()
}
