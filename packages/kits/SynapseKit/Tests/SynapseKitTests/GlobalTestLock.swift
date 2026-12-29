// GlobalTestLock.swift
//
// Process-wide lock for the tests that toggle Intellectus' process-global
// enabled flag, and for the capture benchmark's measured samples, which need
// that flag not to change while they are timed.
//
// Two modes:
//   - exclusive (`withLock`): the SynapseKitTelemetry{Disabled,Enabled,Shape,Conformance,Isolation}Tests.swift
//     suites protect their flag changes and flag-controlled operations through the reset, with store and
//     schema setup outside the lock. Intellectus.setEnabled sets one flag for
//     the whole process, so disabled and enabled operations must not overlap.
//     Nothing else holds the lock while an exclusive holder runs.
//   - shared (`withSharedLock`): CapturePathBenchmarkTests holds it around each
//     measured sample, never around its setup. A shared holder only needs the
//     flag to stay as it is; shared holders do not exclude each other, and they
//     wait only while an exclusive holder runs.
//
// No other test holds it: a test that does only queues behind the ones above,
// and in a suite with `.timeLimit` that queue time counts against the limit.
//
// Capture isolation is not this lock's job. TaskRoutingSink.swift routes each
// sample to the capture bound to the task that emitted it, so a test that does
// not hold this lock cannot land a sample in another test's capture.
//
// Why an async lock rather than an actor method:
//   An actor's run(body:) method does NOT work for this purpose because
//   Swift actors use cooperative multitasking — a suspension point inside
//   the actor method (e.g. `try await body()`) releases the actor's
//   isolation and allows re-entry by another caller before body() finishes.
//   This is actor reentrancy, and it defeats the serialisation intent.
//
//   This actor implements the lock with a checked-continuation waiter queue.
//   acquire(exclusive:) queues the caller when it may not enter; release
//   admits the waiters that may enter now, oldest first. No suspension point
//   exists *inside* the actor that would allow re-entry while the lock is held.
//
// Usage:
//   try await GlobalTestLock.shared.withLock {
//       // flag changes, flag-controlled operations, and the reset
//   }
//   let sample = try await GlobalTestLock.shared.withSharedLock {
//       // one measured sample; returns its duration
//   }
//
// Both release the lock when the body returns or throws. Do not release from
// a Task {} inside a defer: that release runs in a task the test does not
// await, so the test can return while the lock is still held.

import Foundation

/// Process-wide async lock for tests that toggle the Intellectus enabled flag
/// (exclusive) and for the capture benchmark's measured samples (shared).
///
/// Uses a continuation-queue pattern so the lock is fully async-safe:
/// no thread blocking, no DispatchSemaphore, compatible with Swift's
/// cooperative thread pool.
///
/// A shared holder waits only while an exclusive holder runs, never behind an
/// exclusive waiter. An exclusive holder enters whenever no test holds the
/// lock. The benchmark suite is `.serialized`, so its samples cannot overlap
/// as shared holders. Releasing a sample admits a queued exclusive waiter
/// before the next sample, unless an earlier exclusive waiter enters first.
actor GlobalTestLock {
    /// Shared instance — all tests in the process use this same lock.
    static let shared = GlobalTestLock()
    private init() {}

    private var exclusiveHeld = false
    private var sharedHolders = 0
    private var waiters: [(exclusive: Bool, continuation: CheckedContinuation<Void, Never>)] = []

    /// True when a caller in the given mode may take the lock now.
    private func canEnter(exclusive: Bool) -> Bool {
        exclusive ? (!exclusiveHeld && sharedHolders == 0) : !exclusiveHeld
    }

    /// Record a caller entering in the given mode.
    private func enter(exclusive: Bool) {
        if exclusive { exclusiveHeld = true } else { sharedHolders += 1 }
    }

    /// Acquire the lock, exclusive unless `exclusive` is false. Suspends the
    /// caller until it may enter.
    func acquire(exclusive: Bool = true) async {
        if canEnter(exclusive: exclusive) {
            enter(exclusive: exclusive)
            return
        }
        // The actor does NOT suspend here within its own isolation context —
        // withCheckedContinuation suspends the CALLER's task outside the
        // actor. The actor is free to serve other callers (e.g. release())
        // without reentrancy.
        await withCheckedContinuation { (continuation: CheckedContinuation<Void, Never>) in
            waiters.append((exclusive, continuation))
        }
    }

    /// Release the lock taken in the given mode, then admit, oldest first,
    /// every waiter that may now enter: all shared waiters at once, or one
    /// exclusive waiter when nothing holds the lock.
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

    /// Exclusive: acquire, run `body`, then release.
    /// The lock is released even if `body` throws.
    func withLock(_ body: () async throws -> Void) async rethrows {
        await acquire(exclusive: true)
        do {
            try await body()
        } catch {
            release(exclusive: true)
            throw error
        }
        release(exclusive: true)
    }

    /// Shared: acquire, run `body`, release, and return what `body` returned.
    /// For a test that needs the enabled flag not to change and never touches
    /// it. The lock is released even if `body` throws.
    func withSharedLock<T: Sendable>(_ body: () async throws -> T) async rethrows -> T {
        await acquire(exclusive: false)
        do {
            let result = try await body()
            release(exclusive: false)
            return result
        } catch {
            release(exclusive: false)
            throw error
        }
    }
}
