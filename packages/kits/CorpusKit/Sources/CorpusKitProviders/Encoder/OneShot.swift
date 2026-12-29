// OneShot.swift

import Synchronization

/// Decides a wait once. The first `finish` wins; a later one (a late op result) is dropped, not kept.
final class OneShot<V: Sendable>: Sendable {
    private struct State {
        var waiter: CheckedContinuation<V, Never>?
        var outcome: V?
    }
    private let state = Mutex(State())

    func install(_ waiter: CheckedContinuation<V, Never>) {
        let decided = state.withLock { state -> V? in
            if state.outcome == nil { state.waiter = waiter }
            return state.outcome
        }
        if let decided { waiter.resume(returning: decided) }
    }

    func finish(_ outcome: V) {
        let waiter = state.withLock { state -> CheckedContinuation<V, Never>? in
            guard state.outcome == nil else { return nil }
            state.outcome = outcome
            defer { state.waiter = nil }
            return state.waiter
        }
        waiter?.resume(returning: outcome)
    }
}
