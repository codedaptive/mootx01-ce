// TestSupport.swift
//
// Shared setup for this folder's tests: the return flag the admission gate
// tests read to see whether close() has returned.

import Synchronization

/// Set once by the closing task, read by the test without waiting.
final class ReturnFlag: Sendable {
    private let value = Mutex(false)
    var isSet: Bool { value.withLock { $0 } }
    func set() { value.withLock { $0 = true } }
}
