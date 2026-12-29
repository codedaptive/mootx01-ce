// MootMgrConnGate.swift
//
// The bounded concurrency gate of the moot-mgr loopback HTTP server.


import Foundation

// MARK: - Concurrency cap

// The moot-mgr loopback control/read-API server is a single-user local service.
// 16 concurrent connections is generous for any realistic local dashboard or CLI
// tool, and low enough to protect against a caller that opens many blocking
// connections before the auth/control checks run.
//
// The gate is one phase: admission is the cap.
//   1. tryEnqueue() — NON-BLOCKING, on the accept thread. It takes the NSLock,
//      counts the connection if the count is under the cap, and returns. Over
//      the cap it returns false; the connection is shed with HTTP 503 +
//      Retry-After: 1 and the accept thread loops straight back to accept().
//      The accept thread NEVER blocks on the gate.
//   2. An admitted connection gets a spawned Task that serves it. The Task
//      never waits on the gate: admission already reserved its slot.
//   3. release() — called (via defer) when the connection handler exits,
//      including on all error and timeout paths.
//
// Configurable via `MOOT_MGR_HTTP_MAX_CONNECTIONS` environment variable.

/// Maximum concurrent connections for the moot-mgr loopback HTTP server.
///
/// 16 is generous for a single-user local management surface (dashboard, CLI).
/// Connections beyond this cap are shed with HTTP 503 + `Retry-After: 1` rather
/// than allowed to accumulate as unbounded in-flight tasks.
private let MootMgrMaxLoopbackConnections: Int = {
    if let v = ProcessInfo.processInfo.environment["MOOT_MGR_HTTP_MAX_CONNECTIONS"],
       let n = Int(v) {
        return max(1, min(n, 1024))
    }
    return 16
}()

/// Bounded concurrency gate for the moot-mgr loopback HTTP server.
///
/// One phase: the `NSLock`-guarded count is the whole gate. `@unchecked Sendable`
/// because that count is the only shared mutable state, and the lock guards it.
///
/// The accept thread calls `tryEnqueue()` (non-blocking). If it returns `false`
/// the connection is shed immediately with HTTP 503. If it returns `true` the
/// slot is already reserved, and the accept thread dispatches a Task that serves
/// the connection. Call `release()` when the handler finishes — always pair via `defer`.
final class MootMgrConnGate: @unchecked Sendable {
    let maxConcurrent: Int

    /// Number of admitted connections whose handler has not yet released them.
    /// Incremented by tryEnqueue, decremented by release.
    private var activeCount: Int = 0
    private let lock = NSLock()

    init(maxConcurrent: Int = MootMgrMaxLoopbackConnections) {
        self.maxConcurrent = maxConcurrent
    }

    /// Admission check (accept thread, NON-BLOCKING). Returns `true` and increments
    /// the active count if the connection fits within the cap (caller MUST
    /// eventually call `release()`). Returns `false` if the cap is already reached
    /// (caller should shed with HTTP 503 and close the fd).
    ///
    /// This method NEVER blocks: it takes the lock, compares, and returns.
    func tryEnqueue() -> Bool {
        lock.lock()
        defer { lock.unlock() }
        guard activeCount < maxConcurrent else { return false }
        activeCount += 1
        return true
    }

    /// Release an admitted connection. Decrements the active count. Always call
    /// via `defer` in the connection handler to ensure release on all exit paths.
    func release() {
        lock.lock()
        if activeCount > 0 { activeCount -= 1 }
        lock.unlock()
    }

    /// Current active connection count. Informational; used in tests.
    var currentDepth: Int {
        lock.lock()
        defer { lock.unlock() }
        return activeCount
    }
}
