// IntellectusTestLock.swift
//
// Process-wide mutex serialising every LocusKit test that either:
//   (a) touches the Intellectus global singleton (install/setEnabled), or
//   (b) calls a telemetry-emitting function (addDrawer, drawersIn,
//       allDrawers, addKGFact, kgFacts, allKGFacts, addTunnel).
//
// Swift Testing runs suites in parallel, and the Intellectus singleton
// (enabled flag and installed sink) is process-wide. A telemetry test that
// counts events in its sink would miscount if a DrawerStore or KGFact test
// emitted into that sink at the same time. `.serialized` orders tests only
// within one suite, so this lock spans suites.
//
// Disabled-path tests take the lock too: one that runs lock-free can
// interleave with an enabled-path test and corrupt its sink.
//
// Affected tests are `async`, so one actor mutex serves them all with no
// sync/async bridge. `withIntellectusLock` suspends the caller rather than
// blocking a thread, and the actor's FIFO queue means no waiter starves.

import Foundation

// MARK: - Actor-based mutex

/// Serialises tests that share the Intellectus singleton. Waiters resume in FIFO order.
final actor IntellectusTestMutex {
    private var held = false
    private var waiters: [CheckedContinuation<Void, Never>] = []

    /// Acquire the mutex. Suspends the calling task until available.
    func acquire() async {
        if !held {
            held = true
            return
        }
        await withCheckedContinuation { continuation in
            waiters.append(continuation)
        }
    }

    /// Release the mutex and resume the oldest waiter, if any.
    func release() {
        if let next = waiters.first {
            waiters.removeFirst()
            next.resume()
        } else {
            held = false
        }
    }
}

/// Singleton — one instance per process, shared across all test suites.
let intellectusTestMutex = IntellectusTestMutex()

// MARK: - Lock helper

/// Acquire the mutex, run `body`, release on return or throw.
///
/// Affected test functions are `async` and use this helper uniformly.
///
/// A cooperative async mutex (not DispatchSemaphore) stays correct under
/// Swift 6 strict concurrency and never blocks a thread in the cooperative pool.
func withIntellectusLock<R>(
    _ body: () async throws -> R
) async throws -> R {
    await intellectusTestMutex.acquire()
    do {
        let result = try await body()
        await intellectusTestMutex.release()
        return result
    } catch {
        await intellectusTestMutex.release()
        throw error
    }
}
