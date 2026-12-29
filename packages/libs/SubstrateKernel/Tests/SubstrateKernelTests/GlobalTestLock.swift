// GlobalTestLock.swift
//
// Process-wide serialisation lock for SubstrateKernelTests that touch the
// Intellectus global singleton (enabled flag + installed sink).
//
// This lock has one mode: exclusive. Every holder, whether it toggles the
// Intellectus state (nine KernelTelemetryTests tests) or only emits into it
// by calling kernelForCurrentPlatform() (three PortableKernelTests tests and
// one KernelSelectionTests test), runs alone. A shared mode, where emit-only
// holders overlap each other and exclude only the toggling tests, is not
// needed here: the thirteen holders each finish in milliseconds (the whole
// target runs in under a second), so serialising them adds no measurable
// queue time. Add a shared mode only if the holders start to wait on each other.
//
// Background:
//   Swift Testing parallelises @Test functions across suites by default.
//   Any test that (a) calls Intellectus.setEnabled(true) / install(sink:),
//   or (b) calls PortableKernel.kernelForCurrentPlatform() — the package's
//   one emit site (backend_selected) — must hold GlobalTestLock while it
//   runs. Otherwise a concurrent test's factory call emits into the
//   capturing sink and corrupts exact-count assertions.
//
//   Exclusion comes from the isHeld flag and the waiter queue below, not from
//   actor isolation. Actor isolation is released at every suspension point
//   (for example `await body()` in withLock), so another caller can run on the
//   actor while a test body is in flight. That is intended: a caller that
//   arrives while isHeld is set is queued in acquire() and resumed only by
//   release().
//
//   This actor implements an async mutex using a checked-continuation waiter
//   queue. acquire() queues the caller if the lock is already held; release()
//   resumes the oldest waiter (FIFO). isHeld and waiters are changed only in
//   synchronous actor code, so they are consistent at every suspension point.
//
// Usage:
//   await GlobalTestLock.shared.acquire()
//   defer { Task { await GlobalTestLock.shared.release() } }
//   // ... body that requires exclusive access to Intellectus state ...
//
// Alternatively, use the convenience method:
//   await GlobalTestLock.shared.withLock {
//       // test body
//   }
//
// ALL tests in SubstrateKernelTests that toggle Intellectus.setEnabled or
// call kernelForCurrentPlatform() MUST use this lock.

import Foundation

/// Process-wide async mutex for Intellectus singleton isolation in tests.
///
/// Uses a continuation-queue pattern so the mutex is fully async-safe:
/// no thread blocking, no DispatchSemaphore, compatible with Swift's
/// cooperative thread pool.
actor GlobalTestLock {
    /// Shared instance — all tests in the process acquire this same lock.
    static let shared = GlobalTestLock()
    private init() {}

    private var isHeld = false
    private var waiters: [CheckedContinuation<Void, Never>] = []

    /// Acquire the lock. Suspends the caller until the lock is available.
    /// Waiters are resumed FIFO to avoid starvation.
    func acquire() async {
        if !isHeld {
            isHeld = true
            return
        }
        // Lock is held: enqueue this caller and suspend. The await releases
        // actor isolation while this caller waits, so release() can run on the
        // actor. The closure appends the waiter synchronously, before the
        // suspension takes effect.
        await withCheckedContinuation { (continuation: CheckedContinuation<Void, Never>) in
            waiters.append(continuation)
        }
    }

    /// Release the lock. If there are waiters, the oldest is resumed.
    func release() {
        if waiters.isEmpty {
            isHeld = false
        } else {
            let next = waiters.removeFirst()
            next.resume()   // isHeld stays true — passed to the next waiter
        }
    }

    /// Convenience: acquire the lock, run `body`, then release.
    /// The lock is released even if `body` throws.
    func withLock(_ body: () async throws -> Void) async rethrows {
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
