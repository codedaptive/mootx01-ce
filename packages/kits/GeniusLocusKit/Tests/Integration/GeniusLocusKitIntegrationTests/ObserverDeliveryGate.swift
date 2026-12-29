// ObserverDeliveryGate.swift
//
// Test-only fault injection for the P14 suite: the gate DelayedObserverStorage's observer
// parks every change on, except derivation_results. The test releases each wave, and the
// gate signals each park to its subscribers, so the artifact wait wakes to release it.

import Foundation

/// Parks observer notifications until the test permits the next delivery wave.
actor ObserverDeliveryGate {
    private var waiters: [CheckedContinuation<Void, Never>] = []
    private var parkSignals: [UUID: AsyncStream<Void>.Continuation] = [:]
    private var isOpen = false

    /// Parks one notification, unless the test has opened the gate for cleanup.
    /// The park is signalled to every `parkedSignals()` stream on the actor, after
    /// the waiter is stored, so a `releasePending()` that follows a signal finds it.
    func wait() async {
        guard !isOpen else { return }
        await withCheckedContinuation { waiter in
            waiters.append(waiter)
            for signal in parkSignals.values { signal.yield() }
        }
    }

    /// A new stream that yields once per notification parked after this call, and
    /// ends when the gate opens. Each caller gets its own stream: a shared one would
    /// lose a signal taken by an iterator that was then cancelled.
    func parkedSignals() -> AsyncStream<Void> {
        let id = UUID()
        let (signals, continuation) = AsyncStream<Void>.makeStream()
        guard !isOpen else {
            continuation.finish()
            return signals
        }
        continuation.onTermination = { _ in Task { await self.removeParkSignal(id) } }
        parkSignals[id] = continuation
        return signals
    }

    private func removeParkSignal(_ id: UUID) { parkSignals[id] = nil }

    /// Releases notifications already parked; later notifications still wait for the test.
    func releasePending() {
        let pending = waiters
        waiters.removeAll()
        for waiter in pending { waiter.resume() }
    }

    /// Opens permanently so cleanup cannot leave an observer parked, and ends
    /// every `parkedSignals()` stream.
    func open() {
        isOpen = true
        releasePending()
        let signals = parkSignals.values
        parkSignals.removeAll()
        for signal in signals { signal.finish() }
    }
}
