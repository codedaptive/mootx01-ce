// InFlightCounter.swift
//
// InFlightCounter: PersistenceStatsSink's in-flight task counter for backpressure.

import Foundation

/// Thread-safe in-flight counter for backpressure.
/// NSLock-based to avoid Swift 6 Sendable issues with bare mutable state.
final class InFlightCounter: @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0

    /// Increment if below cap. Returns true if the slot was acquired.
    func tryIncrement(cap: Int) -> Bool {
        lock.lock()
        defer { lock.unlock() }
        if count >= cap { return false }
        count += 1
        return true
    }

    func decrement() {
        lock.lock()
        defer { lock.unlock() }
        count = max(0, count - 1)
    }
}
