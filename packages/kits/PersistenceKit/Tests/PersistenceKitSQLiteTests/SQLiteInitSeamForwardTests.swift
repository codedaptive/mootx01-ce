// SQLiteInitSeamForwardTests.swift
//
// The forwarding seam, exercised from PersistenceKit alone.
// `PersistenceKitSQLiteTestSupport` wraps one initialisation seam of the encryption
// library below PersistenceKit for its life, and installs it in that library's
// TaskLocal for the duration of a scope. Each test file of this suite installs the seam only
// through the support module's `withSQLiteInitializeOverride`, so it proves the forwarding
// works for a caller that never touches the encryption library's seam; `SQLCipher` is
// used only for open flags, the result code `SQLITE_OK` and closing handles.
//
// Open vectors use production entry points, `SQLiteOpen.sqliteOpenV2` or
// `SQLiteStorage(configuration:)`, so a refusal is PersistenceKit's real mapping to
// `StorageError.sqliteInitializeFailed(rc:)`. A refused open leaves no handle and
// creates no file. Every connection a test opens is closed before the test returns.
// `syncScopeReturnsTheOperationsValue` and `syncScopeRethrowsTheOperationsError`
// test scope overloads without opening a database.
//
// The seam's initialiser runs once, on the first read of the seam's result, and the
// result is cached. Every initialiser in this suite is deterministic, so no test
// depends on timing or the clock.
//
// Rust's `test_support` re-export and sibling `sqlite_init_seam_forward_tests`
// suite pair the routed-open vectors. Storage opens and Swift scope-overload
// vectors are Swift-specific here. Swift uses TaskLocal inheritance; Rust's
// override is thread-local and is not inherited by spawned threads.
//
// Vector names:
//   V1  refusedRoutedOpenThrowsRC21WithNoHandleAndNoFile
//       refusedStorageOpenThrowsRC21AndCreatesNoFile
//   V2  sameSeamUsedTwiceStaysAtOneInitialiserRunWithTheSameRC
//   V3  zeroSeamDoesNotRefuseTheRoutedOpen
//       zeroSeamLetsTheStorageOpenCreateItsFile
//   V4  scopeRemovesTheSeamOnNormalExit
//       scopeRemovesTheSeamWhenTheOperationThrows
//   V5  nestedScopeRestoresTheOuterSeam
//       throwingInnerScopeRestoresTheOuterSeam
//       asyncScopeRestoresTheOuterSeamWhenTheOperationThrows
//   V6  awaitInsideAsyncScopeSeesTheSeam
//       asyncLetChildInheritsTheSeam
//       detachedTaskDoesNotInheritTheSeam
//   V7  syncScopeReturnsTheOperationsValue
//       syncScopeRethrowsTheOperationsError
//       syncScopeRethrowsTheTypedRefusal

import Foundation
import Synchronization
import Testing
import SQLCipher
import PersistenceKit
import PersistenceKitTestSupport
import PersistenceKitSQLiteTestSupport
@testable import PersistenceKitSQLite

@Suite("SQLite init seam forwarding", .persistenceScratchDirectory)
struct SQLiteInitSeamForwardTests {

    // MARK: - V1: a refused open leaves no handle and creates no file

    /// Under a seam whose rc is 21, `SQLiteOpen.sqliteOpenV2` refuses with
    /// `sqliteInitializeFailed(rc: 21)`, leaves its handle nil, and creates no file at the
    /// path. The seam's initialiser runs on the first read, so the seam reports 0 runs
    /// before the open and 1 run after it.
    @Test func refusedRoutedOpenThrowsRC21WithNoHandleAndNoFile() {
        let url = PersistenceScratchDirectory.url("seam-open-refused.sqlite")
        let seam = SQLiteInitializeOverride { 21 }
        #expect(seam.initialiserRuns == 0, "the initialiser ran before any read")

        let outcome = withSQLiteInitializeOverride(seam) { routedOpen(url.path) }

        #expect(outcome == .refused(rc: 21, handleWasNil: true), "outcome: \(outcome)")
        #expect(!FileManager.default.fileExists(atPath: url.path), "a refused open created \(url.path)")
        #expect(seam.initialiserRuns == 1, "the initialiser ran \(seam.initialiserRuns) times")
    }

    /// The same seam through `SQLiteStorage(configuration:)` throws the same typed refusal,
    /// and the storage open creates no file at the path.
    @Test func refusedStorageOpenThrowsRC21AndCreatesNoFile() {
        let url = PersistenceScratchDirectory.url("seam-storage-refused.sqlite")
        let seam = SQLiteInitializeOverride { 21 }
        #expect(seam.initialiserRuns == 0, "the initialiser ran before any read")

        let thrown = withSQLiteInitializeOverride(seam) { storageOpenError(url) }

        #expect((thrown as? StorageError) == .sqliteInitializeFailed(rc: 21), "thrown: \(describeThrown(thrown))")
        #expect(!FileManager.default.fileExists(atPath: url.path), "a refused storage open created \(url.path)")
        #expect(seam.initialiserRuns == 1, "the initialiser ran \(seam.initialiserRuns) times")
    }

    // MARK: - V2: one seam, two scopes, one initialiser run

    /// Two scopes over one seam. The initialiser returns 21 on its first run and 0 on any
    /// later run, so a second run would show as a successful second open. Both opens are
    /// refused with rc 21, and the initialiser runs once.
    @Test func sameSeamUsedTwiceStaysAtOneInitialiserRunWithTheSameRC() {
        let source = FirstRunRefusal()
        let seam = SQLiteInitializeOverride { source.next() }

        let first = withSQLiteInitializeOverride(seam) { routedOpen() }
        let second = withSQLiteInitializeOverride(seam) { routedOpen() }

        #expect(first == .refused(rc: 21, handleWasNil: true), "first: \(first)")
        #expect(second == first, "second: \(second)")
        #expect(seam.initialiserRuns == 1, "the initialiser ran \(seam.initialiserRuns) times")
    }

    // MARK: - V3: a seam of 0 does not refuse

    /// A seam whose rc is SQLITE_OK does not refuse: the routed open returns a live handle.
    @Test func zeroSeamDoesNotRefuseTheRoutedOpen() {
        let seam = SQLiteInitializeOverride { 0 }

        let outcome = withSQLiteInitializeOverride(seam) { routedOpen() }

        #expect(outcome == .opened, "outcome: \(outcome)")
        #expect(seam.initialiserRuns == 1, "the initialiser ran \(seam.initialiserRuns) times")
    }

    /// A seam whose rc is SQLITE_OK lets the storage open succeed and create its file.
    @Test func zeroSeamLetsTheStorageOpenCreateItsFile() {
        let url = PersistenceScratchDirectory.url("seam-storage-open.sqlite")
        let seam = SQLiteInitializeOverride { 0 }

        let thrown = withSQLiteInitializeOverride(seam) { storageOpenError(url) }

        #expect(thrown == nil, "the storage open was refused: \(describeThrown(thrown))")
        #expect(FileManager.default.fileExists(atPath: url.path), "the storage open created no file")
        #expect(seam.initialiserRuns == 1, "the initialiser ran \(seam.initialiserRuns) times")
    }

    // MARK: - V4: the scope removes the seam when it ends

    /// On normal exit the scope removes the seam: a routed open inside the scope is refused,
    /// and a routed open after the scope is not.
    @Test func scopeRemovesTheSeamOnNormalExit() {
        let seam = SQLiteInitializeOverride { 21 }

        let inside = withSQLiteInitializeOverride(seam) { routedOpen() }
        let after = routedOpen()

        #expect(inside == .refused(rc: 21, handleWasNil: true), "inside: \(inside)")
        #expect(after == .opened, "after the scope: \(after)")
    }

    /// When the operation throws, the scope still removes the seam, and the error reaches the
    /// caller unchanged. The routed open inside the scope is refused before the throw.
    @Test func scopeRemovesTheSeamWhenTheOperationThrows() {
        let seam = SQLiteInitializeOverride { 21 }
        var inside: RoutedOpen = .failed("the scope body did not run")
        let thrown = errorThrown {
            try withSQLiteInitializeOverride(seam) { () throws -> Void in
                inside = routedOpen()
                throw ScopeProbeError()
            }
        }
        let after = routedOpen()

        #expect(inside == .refused(rc: 21, handleWasNil: true), "inside: \(inside)")
        #expect((thrown as? ScopeProbeError) == ScopeProbeError(), "thrown: \(describeThrown(thrown))")
        #expect(after == .opened, "after the throw: \(after)")
    }

    // MARK: - V5: nested scopes

    /// A nested scope installs its own seam for its body and, on exit, restores the outer
    /// seam. The outer seam is refused both before and after the inner scope; the inner seam
    /// (rc 0) lets the open succeed only inside its own scope.
    @Test func nestedScopeRestoresTheOuterSeam() {
        let outer = SQLiteInitializeOverride { 21 }
        let inner = SQLiteInitializeOverride { 0 }

        withSQLiteInitializeOverride(outer) {
            #expect(routedOpen() == .refused(rc: 21, handleWasNil: true), "outer scope")
            withSQLiteInitializeOverride(inner) {
                #expect(routedOpen() == .opened, "inner scope")
            }
            #expect(routedOpen() == .refused(rc: 21, handleWasNil: true), "outer scope after the inner scope exits")
        }
        #expect(routedOpen() == .opened, "after the outer scope")
        #expect(outer.initialiserRuns == 1, "the outer initialiser ran \(outer.initialiserRuns) times")
        #expect(inner.initialiserRuns == 1, "the inner initialiser ran \(inner.initialiserRuns) times")
    }

    /// When a nested scope's operation throws, the nested scope still restores the outer
    /// seam: the inner seam (rc 26) refuses inside its own scope, the error is caught inside
    /// the outer scope unchanged, the outer seam (rc 21) refuses again, and after the outer
    /// scope no seam is in force.
    @Test func throwingInnerScopeRestoresTheOuterSeam() {
        let outer = SQLiteInitializeOverride { 21 }
        let inner = SQLiteInitializeOverride { 26 }

        withSQLiteInitializeOverride(outer) {
            var insideInner: RoutedOpen = .failed("the inner scope body did not run")
            let thrown = errorThrown {
                try withSQLiteInitializeOverride(inner) { () throws -> Void in
                    insideInner = routedOpen()
                    throw ScopeProbeError()
                }
            }
            #expect(insideInner == .refused(rc: 26, handleWasNil: true), "inner scope: \(insideInner)")
            #expect((thrown as? ScopeProbeError) == ScopeProbeError(), "thrown: \(describeThrown(thrown))")
            #expect(routedOpen() == .refused(rc: 21, handleWasNil: true), "outer scope after the inner scope threw")
        }
        #expect(routedOpen() == .opened, "after the outer scope")
        #expect(outer.initialiserRuns == 1, "the outer initialiser ran \(outer.initialiserRuns) times")
        #expect(inner.initialiserRuns == 1, "the inner initialiser ran \(inner.initialiserRuns) times")
    }

    /// Through the async overload, a nested scope whose operation throws after an `await`
    /// still restores the outer seam, and after the outer scope no seam is in force.
    /// Swift-only: the vector exercises TaskLocal across a suspension, which Rust's
    /// thread-local override has no twin for.
    @Test func asyncScopeRestoresTheOuterSeamWhenTheOperationThrows() async {
        let outer = SQLiteInitializeOverride { 21 }
        let inner = SQLiteInitializeOverride { 26 }

        await withSQLiteInitializeOverride(outer) { () async -> Void in
            var insideInner: RoutedOpen = .failed("the inner scope body did not run")
            var thrown: (any Error)?
            do {
                try await withSQLiteInitializeOverride(inner) { () async throws -> Void in
                    await Task.yield()
                    insideInner = routedOpen()
                    throw ScopeProbeError()
                }
            } catch {
                thrown = error
            }
            #expect(insideInner == .refused(rc: 26, handleWasNil: true), "inner scope: \(insideInner)")
            #expect((thrown as? ScopeProbeError) == ScopeProbeError(), "thrown: \(describeThrown(thrown))")
            #expect(routedOpen() == .refused(rc: 21, handleWasNil: true), "outer scope after the inner scope threw")
        }
        #expect(routedOpen() == .opened, "after the outer scope")
        #expect(outer.initialiserRuns == 1, "the outer initialiser ran \(outer.initialiserRuns) times")
        #expect(inner.initialiserRuns == 1, "the inner initialiser ran \(inner.initialiserRuns) times")
    }
}
