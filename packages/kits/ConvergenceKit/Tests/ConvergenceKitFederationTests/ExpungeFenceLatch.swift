// ExpungeFenceLatch.swift: a thread-safe flag a probe gate's `when` predicate reads.

import Foundation

/// A flag that a gate's `when` predicate reads, so a gate can let an enable's own reads through.
final class ExpungeFenceLatch: @unchecked Sendable {
    private let lock = NSLock()
    private var tripped = false

    func trip() {
        lock.lock()
        defer { lock.unlock() }
        tripped = true
    }

    var isTripped: Bool {
        lock.lock()
        defer { lock.unlock() }
        return tripped
    }
}
