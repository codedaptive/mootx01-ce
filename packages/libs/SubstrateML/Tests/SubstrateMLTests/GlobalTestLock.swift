// GlobalTestLock.swift
//
// Process-wide lock for SubstrateMLTests that touch the Intellectus global
// singleton (enabled flag + installed sink) or call code that emits into it.
// Same two-mode design as CorpusKit's GlobalTestLock.swift; keep the two in
// step.
//
// Background:
//   Swift Testing parallelises @Test functions across suites by default.
//   Intellectus is one global: a test that turns monitoring on and installs a
//   capturing sink counts every event that reaches the sink, including events
//   emitted by tests running in parallel. Two kinds of emitters exist in this
//   target:
//     (a) the VizGraph signal algorithms (community detection, eigenvalue
//         centrality, NMF, anomaly detection, matrix decay), which report
//         samples when monitoring is enabled and their emit paths are reached;
//     (b) FloatSimHash.project / FloatSimHash.projectBatch (the first non-empty
//         call selects the platform kernel once per process) and
//         TierContributionFingerprint.build (every call selects it). Kernel
//         selection is PortableKernel.kernelForCurrentPlatform(), which emits
//         `substrate.kernel.backend_selected` through Intellectus.report.
//   A test that reaches an emit path while monitoring is enabled can add an
//   unexpected event to another test's capturing sink. Tests using these paths
//   follow the lock requirements below unless they return before emission.
//
// Two modes:
//   exclusive  `withLock`, `acquire()`. For a test that calls
//              Intellectus.setEnabled / install(sink:) or reads what a sink
//              captured. No shared or other exclusive holder runs while an
//              exclusive holder has the lock; tests that do not take it can run.
//   shared     `withSharedLock`, `acquire(exclusive: false)`. For a test that
//              only calls an emitting VizGraph algorithm (a) or reaches kernel
//              selection (b), never touching Intellectus itself. Shared holders
//              run in parallel with each other and wait only while an exclusive
//              holder has the lock, so its sink never sees their emission.
//              See the lock requirements below for hold duration.
//
// Admission rules:
//   A shared caller waits only for a held exclusive lock, never behind a
//   waiting exclusive caller. An exclusive caller enters whenever no test holds
//   the lock; waiting exclusive callers have no priority over new shared callers.
//   An exclusive caller needs every shared holder to leave, so a long shared
//   hold can delay it. See the lock requirements below.
//
// Why an actor method does not serialise a test body:
//   An actor's run(body:) method does NOT work for this purpose because Swift
//   actors use cooperative multitasking: a suspension point inside the actor
//   method (e.g. `try await body()`) releases the actor's isolation and allows
//   re-entry by another caller before body() finishes. This is actor
//   reentrancy, and it defeats the serialisation intent.
//
//   This actor implements an async lock with a checked-continuation waiter
//   queue. acquire(exclusive:) queues the caller if it may not enter yet;
//   release(exclusive:) admits every waiter that may now enter. Actor state
//   records the holders across suspension and re-entry while a body runs.
//
// Usage:
//   await GlobalTestLock.shared.withLock {
//       // exclusive: toggles monitoring, installs a sink or reads its samples
//   }
//   await GlobalTestLock.shared.withSharedLock {
//       // shared: calls CommunityDetection.detect without touching Intellectus
//   }
//   // See the lock requirements below for hold duration.
//
// The pieces are acquire(exclusive:) and release(exclusive:); the `exclusive:`
// value passed to release must match the one passed to acquire.
//
// Every test in SubstrateMLTests that toggles Intellectus.setEnabled, installs
// a sink or reads one MUST use `withLock`. Every test that only calls an emitting
// VizGraph algorithm (a) on an emit path or reaches kernel selection (b),
// without touching Intellectus itself, MUST use `withSharedLock`. Hold it for
// the whole body for emitting VizGraph algorithms and
// TierContributionFingerprint.build, which selects every call. A test reaching
// selection only through FloatSimHash.project or projectBatch may instead hold
// it around a non-empty call, then run the rest unlocked: selection occurs only
// once per process.

import Foundation

/// Process-wide async lock for Intellectus singleton isolation in tests, with
/// two modes:
/// - exclusive (`withLock`, `acquire()`): a test that toggles monitoring,
///   installs a sink or reads what it captures. No other lock holder runs
///   while it holds the lock; tests that do not take it can run.
/// - shared (`withSharedLock`): a test that only calls an emitting VizGraph
///   algorithm or reaches kernel selection, never touching Intellectus itself.
///   Shared holders run in parallel and wait only while an exclusive holder runs.
///   See the lock requirements above for hold duration.
///
/// A shared caller waits only while an exclusive test holds the lock, never
/// behind a waiting one, so a queued exclusive test does not stall the shared
/// tests that arrive after it. An exclusive caller enters when no test holds
/// the lock, but has no priority over new shared callers.
///
/// Uses a continuation-queue pattern so the lock is fully async-safe: no
/// thread blocking, no DispatchSemaphore, compatible with Swift's cooperative
/// thread pool.
actor GlobalTestLock {
    /// Shared instance — all tests in the process use this same lock.
    static let shared = GlobalTestLock()
    private init() {}

    /// True while an exclusive holder has the lock.
    private var exclusiveHeld = false
    /// Number of shared holders currently inside the lock.
    private var sharedHolders = 0
    /// Callers that could not enter yet, in arrival order. `exclusive` is the
    /// mode each asked for.
    private var waiters: [(exclusive: Bool, continuation: CheckedContinuation<Void, Never>)] = []

    /// Whether a caller asking for `exclusive` mode may enter now. An exclusive
    /// caller needs the lock completely free; a shared caller needs only that no
    /// exclusive holder is inside.
    private func canEnter(exclusive: Bool) -> Bool {
        exclusive ? (!exclusiveHeld && sharedHolders == 0) : !exclusiveHeld
    }

    /// Record one more holder in the given mode.
    private func enter(exclusive: Bool) {
        if exclusive { exclusiveHeld = true } else { sharedHolders += 1 }
    }

    /// Acquire the lock (exclusive unless `exclusive: false`). Suspends the
    /// caller until it may enter.
    func acquire(exclusive: Bool = true) async {
        if canEnter(exclusive: exclusive) {
            enter(exclusive: exclusive)
            return
        }
        // Lock is unavailable in the requested mode: enqueue this caller and
        // suspend. withCheckedContinuation suspends the caller's task so the
        // actor can re-enter to serve release().
        await withCheckedContinuation { (continuation: CheckedContinuation<Void, Never>) in
            waiters.append((exclusive, continuation))
        }
    }

    /// Release the lock taken in the given mode, then admit every waiter that
    /// may now enter: all shared waiters at once, or one exclusive waiter when
    /// the lock is free. Admission records the waiter as a holder before it
    /// resumes, so the lock stays held across the hand-off.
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

    /// Exclusive: acquire, run `body`, release. The lock is released even if
    /// `body` throws.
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

    /// Shared: for a test that only calls an emitting VizGraph algorithm or
    /// reaches kernel selection, never touching Intellectus itself. See the
    /// lock requirements above for hold duration. Acquire, run `body`, release
    /// even if `body` throws.
    func withSharedLock(_ body: () async throws -> Void) async rethrows {
        await acquire(exclusive: false)
        do {
            try await body()
        } catch {
            release(exclusive: false)
            throw error
        }
        release(exclusive: false)
    }
}
