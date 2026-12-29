// CognitionTestMutex.swift
//
// The shared/exclusive test mutex behind withCognitionLock and
// withSharedCognitionLock. Its one instance per test-bundle process is
// cognitionTestMutexInstance.swift.

import Foundation

/// Process-wide shared/exclusive isolation for tests using Intellectus.
/// Matches CorpusKit's GlobalTestLock shared-mode admission policy.
package final actor CognitionTestMutex {
    private var exclusiveHeld = false
    private var sharedHolders = 0
    private var waiters: [(exclusive: Bool, continuation: CheckedContinuation<Void, Never>)] = []

    private func canEnter(exclusive: Bool) -> Bool {
        exclusive ? (!exclusiveHeld && sharedHolders == 0) : !exclusiveHeld
    }

    private func enter(exclusive: Bool) {
        if exclusive { exclusiveHeld = true } else { sharedHolders += 1 }
    }

    /// Acquire in the given mode, suspending until it may enter.
    package func acquire(exclusive: Bool = true) async {
        if canEnter(exclusive: exclusive) {
            enter(exclusive: exclusive)
            return
        }
        await withCheckedContinuation { continuation in
            waiters.append((exclusive, continuation))
        }
    }

    /// Release the acquired mode and resume every waiter that may enter.
    package func release(exclusive: Bool = true) {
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
