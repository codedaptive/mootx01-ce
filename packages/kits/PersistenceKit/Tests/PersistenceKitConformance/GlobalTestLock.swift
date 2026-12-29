// GlobalTestLock.swift
//
// Serialisation lock for tests that touch the Intellectus global singleton
// (enabled flag + installed sink). One instance per test process.
//
// Background:
//   The Intellectus singleton is per process: one enabled flag and one
//   installed sink, shared by every test in the process. GlobalTestLock
//   serialises every holder within one test process.
//
//   Swift Testing runs suites in parallel. `.serialized` orders the tests
//   of one suite only, so the four telemetry suites of a single test target
//   run concurrently with each other and race on the Intellectus singleton.
//   The lock is needed in every layout for that reason alone.
//
//   Which test targets share a process depends on the layout:
//     - `make test-one`: each test target is its own xctest bundle, run
//       in its own process, one after another.
//     - `swift test` (default build system): the same, one bundle and one
//       process per test target, one after another.
//     - `swift test --build-system native`: one bundle
//       (PersistenceKitPackageTests.xctest) and one process. InMemory and
//       SQLite run in it together, so the lock also serialises across the
//       two targets.
//
//   Placing GlobalTestLock in PersistenceKitConformance (a shared .target
//   that both InMemory and SQLite test targets import) gives every test in
//   one process the same `GlobalTestLock.shared`, whatever the layout.
//
//   An actor's withLock pattern would NOT work here because Swift actors
//   use cooperative multitasking — a suspension point inside the actor
//   releases its isolation, allowing re-entry. This actor uses a FIFO
//   continuation-queue mutex: the lock is encoded in `isHeld`/`waiters`
//   state, not in actor isolation.
//
// Usage:
//   try await GlobalTestLock.shared.withLock {
//       // body that exclusively owns the Intellectus singleton
//   }
//
// ALL tests that call Intellectus.setEnabled, Intellectus.install(sink:),
// or any function that emits via Intellectus.report — MUST hold this lock.

import Foundation

/// Process-wide async mutex for Intellectus singleton isolation in tests.
///
/// Placed in PersistenceKitConformance so both PersistenceKitInMemoryTests
/// and PersistenceKitSQLiteTests import the SAME `shared` instance. There is
/// one instance per test process, shared by both test targets when they run
/// in one process.
///
/// Uses a continuation-queue pattern: fully async-safe, no thread blocking,
/// no DispatchSemaphore, compatible with Swift's cooperative thread pool.
public actor GlobalTestLock {
    /// Shared instance — all tests in the process acquire this same lock.
    public static let shared = GlobalTestLock()
    private init() {}

    private var isHeld = false
    private var waiters: [CheckedContinuation<Void, Never>] = []

    /// Acquire the lock. Suspends the caller until the lock is available.
    /// Waiters are resumed FIFO to avoid starvation.
    public func acquire() async {
        if !isHeld {
            isHeld = true
            return
        }
        // Lock is held: enqueue this caller and suspend.
        // withCheckedContinuation suspends the CALLER'S task outside the actor.
        // The actor is free to serve other callers (e.g. release()) without
        // reentrancy. The `isHeld = true` state persists until release() is called.
        await withCheckedContinuation { (continuation: CheckedContinuation<Void, Never>) in
            waiters.append(continuation)
        }
    }

    /// Release the lock. If there are waiters, the oldest is resumed.
    public func release() {
        if waiters.isEmpty {
            isHeld = false
        } else {
            let next = waiters.removeFirst()
            next.resume()   // isHeld stays true — passed directly to the next waiter
        }
    }

    /// Convenience: acquire the lock, run `body`, then release.
    /// The lock is released even if `body` throws.
    public func withLock(_ body: () async throws -> Void) async rethrows {
        await acquire()
        do {
            try await body()
        } catch {
            release()
            throw error
        }
        release()
    }
}
