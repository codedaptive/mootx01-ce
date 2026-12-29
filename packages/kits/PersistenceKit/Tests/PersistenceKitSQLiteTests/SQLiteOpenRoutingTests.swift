// SQLiteOpenRoutingTests.swift
//
// Every SQLite open in PersistenceKitSQLite goes through
// `SQLiteOpen.sqliteOpenV2`. A process initialisation refusal reaches the caller
// as `StorageError.sqliteInitializeFailed(rc:)`, carrying the pinned refusal
// text, and nothing is opened or created at the path (R-261, R-272).
//
// Vector names (the Rust twins use snake_case, with no underscore before a digit):
//   T1  sqliteOpenV2OpensAnInMemoryDatabase                 both ports
//   T2  openRefusalCarriesThePinnedText                     both ports
//   T3  storageOpenIsRefusedAfterAFailedInitialisation      both ports
//   T4  connectionReopenIsRefusedAfterAFailedInitialisation Swift only
//   T5  geometryReopenIsRefusedAfterAFailedInitialisation   Swift only
//   T6  readOnlyOpenIsRefusedAfterAFailedInitialisation     both ports
//   T7  sqliteInitializeFailedRc21DisplayIsPinned           both ports
// Swift T3-T6 exercise refused opens through EstateEncryption's TaskLocal seam,
// reached through PersistenceKitSQLiteTestSupport without exposing an
// EstateEncryption type. PersistenceKit's Rust `test-support` feature forwards
// EstateEncryption's thread-local `test-init-seam` and re-exports its seam.
// Rust's T3 twin drives `SqliteStorage::new`; T6 drives a read-only open through
// the seam. T4-T5 are Swift-only: Rust has no reopen or geometry-swap path.

import Foundation
import Testing
import SQLCipher
import PersistenceKit
import PersistenceKitTestSupport
import PersistenceKitSQLiteTestSupport
@testable import PersistenceKitSQLite

/// The shared rc-21 description vector, byte-equal to EstateEncryption's text.
private let pinnedRefusalRC21 = "SQLite failed to initialise in this process (rc=21); every open routed through "
    + "sqliteOpenV2 is refused until the process restarts, and nothing was opened"

@Suite("SQLite open routing", .persistenceScratchDirectory)
struct SQLiteOpenRoutingTests {

    /// `SQLiteOpen.sqliteOpenV2` opens a live connection: `:memory:` returns
    /// SQLITE_OK with a non-nil handle, and a `SELECT 1` runs on it.
    @Test func sqliteOpenV2OpensAnInMemoryDatabase() throws {
        var handle: OpaquePointer?
        defer { sqlite3_close_v2(handle) }
        let rc = try SQLiteOpen.sqliteOpenV2(":memory:", &handle, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        #expect(rc == SQLITE_OK, "rc \(rc)")
        try #require(handle != nil, "a successful open left no handle")

        var statement: OpaquePointer?
        defer { sqlite3_finalize(statement) }
        let prepareRC = sqlite3_prepare_v2(handle, "SELECT 1", -1, &statement, nil)
        #expect(prepareRC == SQLITE_OK, "prepare rc \(prepareRC)")
        #expect(sqlite3_step(statement) == SQLITE_ROW, "SELECT 1 did not return a row")
        #expect(sqlite3_column_int(statement, 0) == 1, "SELECT 1 did not return 1")
    }

    /// The public storage error renders the rc21 refusal without a backend prefix.
    @Test func sqliteInitializeFailedRc21DisplayIsPinned() {
        #expect(String(describing: StorageError.sqliteInitializeFailed(rc: 21)) == pinnedRefusalRC21)
    }

    /// The production entry point translates the seam's refusal into the typed
    /// case, whose description is the shared rc-21 vector with no prefix.
    @Test func openRefusalCarriesThePinnedText() throws {
        let seam = SQLiteInitializeOverride { 21 }
        var handle: OpaquePointer?
        defer { sqlite3_close_v2(handle) }
        let thrown = withSQLiteInitializeOverride(seam) {
            errorThrown {
                _ = try SQLiteOpen.sqliteOpenV2(
                    ":memory:", &handle, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
            }
        }
        let error = try #require(thrown, "the open succeeded despite failed initialisation")
        #expect((error as? StorageError) == .sqliteInitializeFailed(rc: 21), "thrown: \(error)")
        #expect(Array(String(describing: error).utf8) == Array(pinnedRefusalRC21.utf8))
        #expect(handle == nil, "a refused open returned a handle")
        #expect(seam.initialiserRuns == 1)
    }

    /// With SQLite's first initialisation recorded as failed, opening a storage is refused. The
    /// refusal reaches the caller unchanged, nothing is created at the path, and a second open of
    /// the same path under the same seam is refused the same way. The seam's initialiser runs once.
    @Test func storageOpenIsRefusedAfterAFailedInitialisation() throws {
        let url = PersistenceScratchDirectory.url("refused.sqlite")
        let seam = SQLiteInitializeOverride { 21 }
        let expected = StorageError.sqliteInitializeFailed(rc: 21)

        for attempt in 1...2 {
            let thrown = withSQLiteInitializeOverride(seam) {
                storageOpenError(url)
            }
            #expect(
                (thrown as? StorageError) == expected,
                "attempt \(attempt): thrown \(describeThrown(thrown))")
            #expect(
                !FileManager.default.fileExists(atPath: url.path),
                "attempt \(attempt): a refused open created \(url.path)")
        }
        #expect(seam.initialiserRuns == 1, "the initialiser ran \(seam.initialiserRuns) times")
    }

    /// Reopen closes the live handle before the failed initialisation check;
    /// subsequent attempts stay typed and leave the connection closed.
    /// Swift only: Rust has no reopen (PERSISTENCEKIT_INTERFACE § 7, row "Reopen after close").
    @Test func connectionReopenIsRefusedAfterAFailedInitialisation() throws {
        let connection = try SQLiteConnection(
            url: PersistenceScratchDirectory.url("reopen-refused.sqlite"), busyTimeout: 5.0)
        defer { connection.close() }
        try connection.exec("SELECT 1")
        let seam = SQLiteInitializeOverride { 21 }

        for attempt in 1...2 {
            let thrown = withSQLiteInitializeOverride(seam) {
                errorThrown { try connection.reopen() }
            }
            #expect(
                (thrown as? StorageError) == .sqliteInitializeFailed(rc: 21),
                "attempt \(attempt): thrown \(describeThrown(thrown))")
            #expect(connection.handle == nil)
        }
        #expect(seam.initialiserRuns == 1)
    }

    /// The geometry swap has its own open path; it must not wrap the refusal
    /// or install a handle when the process initialisation check fails.
    /// Swift only: Rust has no geometry swap (PERSISTENCEKIT_INTERFACE § 7, row "Reopen after geometry swap").
    @Test func geometryReopenIsRefusedAfterAFailedInitialisation() throws {
        let connection = try SQLiteConnection(
            url: PersistenceScratchDirectory.url("geometry-refused.sqlite"), busyTimeout: 5.0)
        defer { connection.close() }
        connection.close()
        let seam = SQLiteInitializeOverride { 21 }

        for attempt in 1...2 {
            let thrown = withSQLiteInitializeOverride(seam) {
                errorThrown { try connection.reopenAfterGeometrySwap() }
            }
            #expect(
                (thrown as? StorageError) == .sqliteInitializeFailed(rc: 21),
                "attempt \(attempt): thrown \(describeThrown(thrown))")
            #expect(connection.handle == nil)
        }
        #expect(seam.initialiserRuns == 1)
    }

    /// A read-only open uses the same production entry point and preserves
    /// both the typed refusal and the existing database's bytes.
    @Test func readOnlyOpenIsRefusedAfterAFailedInitialisation() throws {
        let url = PersistenceScratchDirectory.url("readonly-refused.sqlite")
        let connection = try SQLiteConnection(url: url, busyTimeout: 5.0)
        defer { connection.close() }
        connection.close()
        let before = try Data(contentsOf: url)
        let seam = SQLiteInitializeOverride { 21 }
        var handle: OpaquePointer?
        defer { sqlite3_close_v2(handle) }

        for attempt in 1...2 {
            let thrown = withSQLiteInitializeOverride(seam) {
                errorThrown {
                    _ = try SQLiteOpen.sqliteOpenV2(url.path, &handle, SQLITE_OPEN_READONLY, nil)
                }
            }
            #expect(
                (thrown as? StorageError) == .sqliteInitializeFailed(rc: 21),
                "attempt \(attempt): thrown \(describeThrown(thrown))")
            #expect(handle == nil)
            #expect(try Data(contentsOf: url) == before)
        }
        #expect(seam.initialiserRuns == 1)
    }
}
