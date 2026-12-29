// Process-wide serialisation lock for tests that touch the Intellectus
// global singleton (enabled flag + installed sink).
//
// Background:
//   Swift Testing parallelises @Test functions across suites by default.
//   Any test that (a) calls Intellectus.setEnabled(true) / install(sink:),
//   or (b) calls a CorpusKit method that emits (BundleStore.insert,
//   HybridRecall.recall), must hold GlobalTestLock while monitoring is on.
//   Otherwise a concurrent test's CorpusKit call will emit into the
//   capturing sink and corrupt exact-count assertions.
//
//   An actor's run(body:) method does NOT work for this purpose because
//   Swift actors use cooperative multitasking — a suspension point inside
//   the actor method (e.g. `try await body()`) releases the actor's
//   isolation and allows re-entry by another caller before body() finishes.
//   This is actor reentrancy, and it defeats the serialisation intent.
//
//   This actor implements a proper async mutex using a checked-continuation
//   waiter queue. acquire() queues the caller when the lock is not free for
//   its mode. release() admits the queue's next phase when the lock is free:
//   consecutive shared waiters at the head, or one exclusive waiter. A waiting
//   caller suspends outside the actor, through withCheckedContinuation.
//   Admission is decided by the flags in the actor, not by actor isolation,
//   so a holder may suspend in its body while others acquire and release.
//
//   Kits that adopt IntellectusLib self-report telemetry use this same pattern.
//
// Usage:
//   await GlobalTestLock.shared.withLock {
//       // test body that turns monitoring on or counts captured metrics
//   }
//   await GlobalTestLock.shared.withSharedLock {
//       // test body that only emits (BundleStore.insert, HybridRecall.recall)
//   }
//
// The four test targets, CorpusKitTests, CorpusKitWholeRecordDenseTests,
// CorpusKitTelemetryCaptureTests and the integration group's CorpusKitIntegrationTests
// (Package.swift appends it only under GROUP=integration), use this lock through
// CorpusKitTestSupport.
// Tests that only emit take shared mode; tests that control monitoring or install
// a sink take exclusive mode.
// Shared-only and lock-free float outcome checks live in CorpusKitWholeRecordDenseTests;
// the capture target's same-named FloatLaneOutcomeTests.swift holds telemetry captures.
//
// The xcodebuild runner launches a separate process per test bundle. Each process
// has its own lock instance and Intellectus singleton; the lock does not coordinate
// across processes. CorpusKitTests and CorpusKitWholeRecordDenseTests contain no
// exclusive holder, so their shared callers do not wait behind a telemetry capture.
// The capture target takes only exclusive mode, its emitting preparation included,
// so no shared holder waits behind a capture in that process. Its suites are nested
// in one `.serialized` parent suite (`CorpusKitTelemetryCapture`), so its tests run
// one at a time instead of queueing on the exclusive lock; the lock still separates
// them from the other unit targets when one `swift test` process runs all three.

import Foundation

/// Process-wide async lock for Intellectus singleton isolation in tests, with two modes:
/// - exclusive (`withLock`, `acquire()`): a test that turns monitoring on or installs a
///   capturing sink, and counts what it captures. No other lock holder runs while it holds the lock; tests that
///   do not take the lock still run.
/// - shared (`withSharedLock`): a test that only calls code that emits (BundleStore.insert,
///   HybridRecall.recall) and never touches Intellectus itself. Shared holders run in
///   parallel with each other. A queued exclusive caller blocks new shared entries.
/// Waiters enter in arrival order, batching consecutive shared callers at the head of
/// the queue. An exclusive caller enters after earlier holders finish; shared callers
/// queued behind it enter after it releases, before any later exclusive caller.
public actor GlobalTestLock {
    /// Shared instance: every lock-taking test in the four test targets uses this same lock.
    public static let shared = GlobalTestLock()
    private init() {}

    private var exclusiveHeld = false
    private var sharedHolders = 0
    private var waiters: [(exclusive: Bool, continuation: CheckedContinuation<Void, Never>)] = []

    private func canEnter(exclusive: Bool) -> Bool {
        waiters.isEmpty && !exclusiveHeld && (!exclusive || sharedHolders == 0)
    }

    private func enter(exclusive: Bool) {
        if exclusive { exclusiveHeld = true } else { sharedHolders += 1 }
    }

    /// Acquire the lock (exclusive unless `exclusive: false`). Suspends the caller until
    /// it may enter.
    public func acquire(exclusive: Bool = true) async {
        if canEnter(exclusive: exclusive) {
            enter(exclusive: exclusive)
            return
        }
        // While acquire() is suspended here the actor is reentrant: release() and other
        // acquire() calls run on it. That is safe because admission is decided by the
        // exclusiveHeld / sharedHolders flags and the waiters queue, not by the actor's
        // isolation, and release() resumes this continuation once the flags allow entry.
        await withCheckedContinuation { (continuation: CheckedContinuation<Void, Never>) in
            waiters.append((exclusive, continuation))
        }
    }

    /// Release the lock taken in the given mode. When all holders finish, admit
    /// one exclusive caller or the consecutive shared callers at the queue's head.
    public func release(exclusive: Bool = true) {
        if exclusive { exclusiveHeld = false } else { sharedHolders -= 1 }
        guard !exclusiveHeld, sharedHolders == 0, let first = waiters.first else { return }
        if first.exclusive {
            waiters.removeFirst()
            enter(exclusive: true)
            first.continuation.resume()
            return
        }
        while let next = waiters.first, !next.exclusive {
            waiters.removeFirst()
            enter(exclusive: false)
            next.continuation.resume()
        }
    }

    /// Exclusive: acquire, run `body`, release (also when `body` throws).
    public func withLock(_ body: () async throws -> Void) async rethrows {
        await acquire(exclusive: true)
        do { try await body() } catch { release(exclusive: true); throw error }
        release(exclusive: true)
    }

    /// Shared: for a test that emits but never touches Intellectus itself.
    public func withSharedLock(_ body: () async throws -> Void) async rethrows {
        await acquire(exclusive: false)
        do { try await body() } catch { release(exclusive: false); throw error }
        release(exclusive: false)
    }
}
