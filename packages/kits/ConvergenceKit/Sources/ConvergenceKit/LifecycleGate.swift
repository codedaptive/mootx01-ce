// LifecycleGate.swift
//
// A FIFO turnstile for async callers. The engine wrappers run enable and
// disable inside one turn each, so those calls take effect one at a time, in
// the order they arrive at the gate (two tasks started in one order can arrive
// in the other). An actor alone does not give that: it is reentrant across
// awaits, so a second call can start while the first is suspended mid-way.

/// Hands out one turn at a time, in arrival order at the actor.
package actor LifecycleGate {
    private var held = false
    private var waiters: [CheckedContinuation<Void, Never>] = []

    package init() {}

    /// Returns once the caller holds the turn. Free: returns at once. Held: suspends until every earlier caller has
    /// released, FIFO by arrival at the actor. Waiting ignores task cancellation.
    package func acquire() async {
        guard held else {
            held = true
            return
        }
        await withCheckedContinuation { waiters.append($0) }
    }

    /// Ends the caller's turn. Hands it straight to the first waiter (the gate stays held), else marks the gate free.
    /// Only the holder calls it.
    package func release() {
        guard !waiters.isEmpty else {
            held = false
            return
        }
        // `held` stays true: the turn passes directly, so no new caller can take it in between.
        waiters.removeFirst().resume()
    }

    /// Runs `body` inside one turn: acquires, runs it, and releases whether it returns or throws.
    /// Returns the body's value; rethrows its error.
    nonisolated package func withTurn<T: Sendable>(_ body: @Sendable () async throws -> T) async rethrows -> T {
        await acquire()
        do {
            let value = try await body()
            await release()
            return value
        } catch {
            await release()
            throw error
        }
    }

    /// Callers suspended in acquire(), behind the holder. Tests use it to know a call is queued.
    package var waitingCount: Int { waiters.count }
}
