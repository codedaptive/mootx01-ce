// SQLiteInitSeamForwardTests+TasksAndSyncScope.swift
// SQLiteInitSeamForwardTests: task inheritance of the async scope (V6) and the synchronous scope (V7).

import Foundation
import Synchronization
import Testing
import SQLCipher
import PersistenceKit
import PersistenceKitTestSupport
import PersistenceKitSQLiteTestSupport
@testable import PersistenceKitSQLite

extension SQLiteInitSeamForwardTests {

    // MARK: - V6: the async scope and task inheritance

    /// An `await` inside an async scope runs under the seam, so a routed open after the
    /// suspension is refused.
    @Test func awaitInsideAsyncScopeSeesTheSeam() async {
        let seam = SQLiteInitializeOverride { 21 }

        let outcome = await withSQLiteInitializeOverride(seam) { () async -> RoutedOpen in
            await Task.yield()
            return routedOpen()
        }

        #expect(outcome == .refused(rc: 21, handleWasNil: true), "outcome: \(outcome)")
        #expect(seam.initialiserRuns == 1, "the initialiser ran \(seam.initialiserRuns) times")
    }

    /// A child task created with `async let` inherits the scope's task-locals, so its open is
    /// refused as well.
    @Test func asyncLetChildInheritsTheSeam() async {
        let seam = SQLiteInitializeOverride { 21 }

        let outcome = await withSQLiteInitializeOverride(seam) { () async -> RoutedOpen in
            async let child = routedOpen()
            return await child
        }

        #expect(outcome == .refused(rc: 21, handleWasNil: true), "child outcome: \(outcome)")
        #expect(seam.initialiserRuns == 1, "the initialiser ran \(seam.initialiserRuns) times")
    }

    /// `Task.detached` does not inherit task-locals, so its open is not refused and the seam
    /// is never read by it. The parent task still sees the seam after the detached task
    /// finishes, so the parent's open is refused.
    @Test func detachedTaskDoesNotInheritTheSeam() async {
        let seam = SQLiteInitializeOverride { 21 }

        let (detachedOutcome, parentOutcome) = await withSQLiteInitializeOverride(seam) { () async -> (RoutedOpen, RoutedOpen) in
            let detached = await Task.detached { routedOpen() }.value
            return (detached, routedOpen())
        }

        #expect(detachedOutcome == .opened, "detached outcome: \(detachedOutcome)")
        #expect(parentOutcome == .refused(rc: 21, handleWasNil: true), "parent outcome: \(parentOutcome)")
        #expect(seam.initialiserRuns == 1, "the initialiser ran \(seam.initialiserRuns) times")
    }

    // MARK: - V7: the synchronous scope

    /// The synchronous scope returns the operation's value.
    @Test func syncScopeReturnsTheOperationsValue() {
        let seam = SQLiteInitializeOverride { 21 }

        let value = withSQLiteInitializeOverride(seam) { () -> Int in 7 }

        #expect(value == 7, "value: \(value)")
    }

    /// An error thrown by the synchronous operation reaches the caller unchanged.
    @Test func syncScopeRethrowsTheOperationsError() {
        let seam = SQLiteInitializeOverride { 21 }

        let thrown = errorThrown {
            try withSQLiteInitializeOverride(seam) { () throws -> Void in throw ScopeProbeError() }
        }

        #expect((thrown as? ScopeProbeError) == ScopeProbeError(), "thrown: \(describeThrown(thrown))")
    }

    /// A typed refusal from a routed open inside the synchronous scope is rethrown unchanged,
    /// and the handle the open was given stays nil.
    @Test func syncScopeRethrowsTheTypedRefusal() {
        let seam = SQLiteInitializeOverride { 21 }
        var handle: OpaquePointer?
        defer { sqlite3_close_v2(handle) }

        let thrown = errorThrown {
            try withSQLiteInitializeOverride(seam) { () throws -> Void in
                _ = try SQLiteOpen.sqliteOpenV2(
                    ":memory:", &handle, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
            }
        }

        #expect((thrown as? StorageError) == .sqliteInitializeFailed(rc: 21), "thrown: \(describeThrown(thrown))")
        #expect(handle == nil, "a refused open returned a handle")
    }
}
