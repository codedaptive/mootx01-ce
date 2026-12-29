// IntellectusTestLock.swift
//
// Process-wide reader/writer lock for participating GeniusLocusKit tests:
//   (a) singleton mutation and exact-count telemetry tests hold it exclusively;
//   (b) emit-only tests hold it shared, excluding singleton changes without
//       serialising unrelated estates behind expensive recall fixtures.
//
// WHY THIS IS NECESSARY
// Swift Testing runs test functions from different suites concurrently.
// The `.serialized` trait on a suite serialises tests WITHIN that suite
// but does not prevent tests from OTHER suites running in parallel.
// The Intellectus singleton (enabled flag + installed sink) is
// process-wide state. A telemetry test that installs a capturing sink
// and enables monitoring, running concurrently with a CoordinatorLifecycle
// or VerbSurface test that emits into that same sink, corrupts the
// telemetry test's exact-count assertions — producing intermittent
// failures under the default parallel runner.
//
// SOLUTION (mirrors CorpusKit's GlobalTestLock)
// A disabled-path test that runs lock-free can interleave with an enabled
// telemetry test and corrupt its counts. Emit-only callers therefore take
// shared access; tests that install a sink or change monitoring take exclusive
// access. Only the latter need to exclude every other participating caller.
//
// IMPLEMENTATION (Swift 6 strict concurrency)
// All affected test functions are declared `async` (Swift Testing
// supports both sync and async test functions). This allows a single
// async mutex to be used uniformly, with no sync/async bridge.
//
// `withIntellectusLock` suspends the calling task cooperatively (no thread
// is blocked). Emit-only callers pass `exclusive: false`; singleton writers
// retain the default exclusive mode.
//
// Writers have priority: a queued writer blocks newly arriving readers.
// Existing readers finish, then the first waiting writer enters. Readers
// resume together only when no writer is held or queued. Keep shared holds
// around emitting operations, not expensive fixture setup.

import Foundation

/// Singleton — one instance per process, shared across all test suites.
let intellectusTestMutex = IntellectusTestMutex()

// MARK: - Lock helper

/// Acquire shared or exclusive access, run `body`, release on return or throw.
///
/// ALL affected test functions are declared `async` to use this helper
/// uniformly. Swift Testing supports async test functions; the runner
/// handles them correctly and no behaviour changes are visible to tests.
///
/// Using a cooperative async mutex (not DispatchSemaphore) ensures
/// correctness under Swift 6 strict concurrency and avoids blocking
/// any thread in the cooperative thread pool.
public func withIntellectusLock<R>(
    exclusive: Bool = true,
    _ body: () async throws -> R
) async throws -> R {
    await intellectusTestMutex.acquire(exclusive: exclusive)
    do {
        let result = try await body()
        await intellectusTestMutex.release(exclusive: exclusive)
        return result
    } catch {
        await intellectusTestMutex.release(exclusive: exclusive)
        throw error
    }
}
