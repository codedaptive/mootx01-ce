// IntellectusTestMutex.swift
//
// The reader/writer actor behind `withIntellectusLock` (IntellectusTestLock.swift):
// writers have priority, readers share; see that file for why the lock exists.

import Foundation

/// Isolates Intellectus writers while allowing emit-only tests to run together.
final actor IntellectusTestMutex {
    private var exclusiveHeld = false
    private var sharedHolders = 0
    private var waiters: [(exclusive: Bool, continuation: CheckedContinuation<Void, Never>)] = []

    private func canEnter(exclusive: Bool) -> Bool {
        exclusive ? (!exclusiveHeld && sharedHolders == 0)
            : (!exclusiveHeld && !waiters.contains { $0.exclusive })
    }

    private func enter(exclusive: Bool) {
        if exclusive { exclusiveHeld = true } else { sharedHolders += 1 }
    }

    /// Acquire the requested mode, suspending cooperatively until it is available.
    func acquire(exclusive: Bool = true) async {
        if canEnter(exclusive: exclusive) {
            enter(exclusive: exclusive)
            return
        }
        await withCheckedContinuation { continuation in
            waiters.append((exclusive, continuation))
        }
    }

    /// Release the held mode; admit the first waiting writer before any readers.
    func release(exclusive: Bool = true) {
        if exclusive { exclusiveHeld = false } else { sharedHolders -= 1 }
        var index = 0
        while index < waiters.count {
            let next = waiters[index]
            if canEnter(exclusive: next.exclusive) {
                waiters.remove(at: index)
                enter(exclusive: next.exclusive)
                next.continuation.resume()
            } else {
                index += 1
            }
        }
    }
}
