// SQLiteInitOnceTests.swift
//
// The process's first `sqlite3_initialize()` result is recorded once, and every SQLite open in the
// zone's Swift sources is refused while that result is not `SQLITE_OK`. The Rust twins are in
// `rust/src/sqlite_init_once_tests.rs` (SPEC § 9 P-10, § 10). SQLCipher's extra initialisation can fail
// after SQLite has marked itself initialised, so a later `sqlite3_initialize()` returns `SQLITE_OK`
// and would hide the failure. These tests drive the refusal through the seam into each open path:
// `sqliteOpenV2` itself, `openRaw`, the linked-engine check, and the estate manifest check. A
// refusal must reach the caller unchanged, with nothing created at the path.
// Default lane: unfenced.

import Foundation
import SQLCipher
import Synchronization
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator

/// The refusal `sqliteOpenV2` throws for a recorded result of `rc`.
private func refusal(_ rc: Int32) -> Migrator.MigrationError {
    .sqliteInitializeFailed(rc: rc)
}

/// A `Sendable` cell that records whether a file existed, written from a `@Sendable` seam closure.
private final class ExistenceRecord: Sendable {
    private let box = Mutex<Bool?>(nil)

    func record(_ exists: Bool) {
        box.withLock { $0 = exists }
    }

    var recorded: Bool? {
        box.withLock { $0 }
    }
}

/// The error `sqliteOpenV2` throws for this path, or nil when it returns. `handle` is passed
/// through, so a caller can check what the call left in it.
private func sqliteOpenError(_ path: String, handle: inout OpaquePointer?) -> (any Error)? {
    do {
        _ = try Migrator.sqliteOpenV2(path, &handle, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        return nil
    } catch {
        return error
    }
}

/// The error `openRaw(path:)` throws for this path, or nil when it opens. A connection it opens is
/// closed here, so no test leaks one.
private func openRawError(_ path: String) -> (any Error)? {
    do {
        let db = try Migrator.openRaw(path: path)
        sqlite3_close_v2(db)
        return nil
    } catch {
        return error
    }
}

/// The error `checkLinkedEngine()` throws, or nil when it passes.
private func linkedEngineError() -> (any Error)? {
    do {
        try Migrator.checkLinkedEngine()
        return nil
    } catch {
        return error
    }
}

/// The error `encryptedEstate(in:)` throws for this directory, or nil when it returns.
private func encryptedEstateError(in directory: URL) -> (any Error)? {
    do {
        _ = try Migrator.encryptedEstate(in: directory)
        return nil
    } catch {
        return error
    }
}

/// A valid estate manifest that records an encrypted estate. It passes `manifestShapeCheck`, so the
/// check reaches its in-memory SQLite connection.
private func encryptedManifest() -> Data {
    Data(("{\"fileVersion\":1,\"name\":\"default\",\"schemaVersion\":1,"
        + "\"formatVersion\":{\"major\":1,\"minor\":8},\"encryption\":\"encrypted\","
        + "\"created\":\"2026-10-17T00:00:00Z\"}").utf8)
}

@Suite("SQLite init once")
struct SQLiteInitOnceTests {

    /// A recorded failure refuses each open, and the seam's initialiser runs exactly once. Each
    /// refused open leaves a nil handle and creates no file. The handle starts non-nil: it is a real
    /// in-memory connection, opened before the seam is set, so a refusal that left the handle in
    /// place fails the nil check. Any handle a missing guard returns is closed on every exit.
    @Test("T1: a recorded failure refuses every open, and the initialiser runs once")
    func t1RefusesAfterARecordedFailure() throws {
        let dir = try makeScratchDirectory(prefix: "ee-sqlite-init")
        defer { try? FileManager.default.removeItem(at: dir) }
        let path = dir.appendingPathComponent("refused.sqlite").path
        let seam = Migrator.SQLiteInitializeOverride { SQLITE_NOMEM }

        // The sentinel is opened before the seam is set, so it is a live connection on the real path.
        var sentinel: OpaquePointer?
        let sentinelRC = try Migrator.sqliteOpenV2(
            ":memory:", &sentinel, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        try #require(
            sentinelRC == SQLITE_OK && sentinel != nil, "the sentinel connection did not open: rc \(sentinelRC)")
        defer { sqlite3_close_v2(sentinel) }

        Migrator.$sqliteInitializeOverride.withValue(seam) {
            for attempt in 1...2 {
                var handle = sentinel
                defer {
                    // A handle a missing guard returned is closed here. The sentinel is not: the
                    // test closes it once, above.
                    if let opened = handle, opened != sentinel { sqlite3_close_v2(opened) }
                }
                let thrown = sqliteOpenError(path, handle: &handle)
                #expect(
                    thrown as? Migrator.MigrationError == refusal(SQLITE_NOMEM),
                    "attempt \(attempt): thrown \(describeThrown(thrown, ifNone: "no error"))")
                #expect(handle == nil, "attempt \(attempt): a refused open left the handle in place")
                #expect(
                    !FileManager.default.fileExists(atPath: path),
                    "attempt \(attempt): a refused open created \(path)")
            }
        }
        #expect(seam.initialiserRuns == 1, "the initialiser ran \(seam.initialiserRuns) times")
    }

    /// The seam's initialiser runs before the open, after the live initialiser has been read. The
    /// file does not exist when it runs, and the open creates it and returns SQLITE_OK.
    @Test("T2: the first call initialises before it opens")
    func t2InitialisesBeforeItOpens() throws {
        let dir = try makeScratchDirectory(prefix: "ee-sqlite-init")
        defer { try? FileManager.default.removeItem(at: dir) }
        let path = dir.appendingPathComponent("first.sqlite").path
        let existed = ExistenceRecord()
        let seam = Migrator.SQLiteInitializeOverride {
            existed.record(FileManager.default.fileExists(atPath: path))
            return SQLITE_OK
        }

        var handle: OpaquePointer?
        defer { sqlite3_close_v2(handle) }
        let rc = try Migrator.$sqliteInitializeOverride.withValue(seam) {
            try Migrator.sqliteOpenV2(path, &handle, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        }
        #expect(rc == SQLITE_OK, "rc \(rc)")
        #expect(handle != nil, "a successful open left no handle")
        #expect(
            existed.recorded == false,
            "the file existed, or the initialiser did not run, when it ran: \(String(describing: existed.recorded))")
        #expect(FileManager.default.fileExists(atPath: path), "the open created no file at \(path)")
        #expect(seam.initialiserRuns == 1, "the initialiser ran \(seam.initialiserRuns) times")
    }

    /// The refusal text is pinned byte for byte for rc 7.
    @Test("T3: the refusal message is pinned byte for byte for rc 7")
    func t3MessageIsPinned() {
        let expected = "SQLite failed to initialise in this process (rc=7); every open routed through "
            + "sqliteOpenV2 is refused until the process restarts, and nothing was opened"
        let text = Migrator.MigrationError.sqliteInitializeFailed(rc: 7).description
        #expect(Array(text.utf8) == Array(expected.utf8), "text: \(text)")
    }

    /// On the live SQLite, initialisation succeeds and an in-memory open returns SQLITE_OK. No seam
    /// is set.
    @Test("T4: the live SQLite initialises and opens a memory database")
    func t4LiveSQLiteOpens() throws {
        #expect(Migrator.sqliteInitializeResult == SQLITE_OK, "recorded rc \(Migrator.sqliteInitializeResult)")
        var handle: OpaquePointer?
        defer { sqlite3_close_v2(handle) }
        let rc = try Migrator.sqliteOpenV2(":memory:", &handle, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        #expect(rc == SQLITE_OK, "rc \(rc)")
    }

    /// `openRaw` reaches the refusal before it creates anything at the path.
    @Test("T5: openRaw is refused with nothing created at the path")
    func t5OpenRawRoutesThroughTheRefusal() throws {
        let dir = try makeScratchDirectory(prefix: "ee-sqlite-init")
        defer { try? FileManager.default.removeItem(at: dir) }
        let path = dir.appendingPathComponent("raw.sqlite").path
        let seam = Migrator.SQLiteInitializeOverride { SQLITE_NOMEM }

        let thrown = Migrator.$sqliteInitializeOverride.withValue(seam) { openRawError(path) }
        #expect(thrown as? Migrator.MigrationError == refusal(SQLITE_NOMEM), "thrown: \(describeThrown(thrown, ifNone: "no error"))")
        #expect(!FileManager.default.fileExists(atPath: path), "a refused openRaw created \(path)")
    }

    /// The linked-engine check reads the live cipher version through `sqliteOpenV2`, so the refusal
    /// reaches it unchanged.
    @Test("T6: the linked-engine check is refused when SQLite did not initialise")
    func t6LinkedEngineCheckRoutesThroughTheRefusal() {
        let seam = Migrator.SQLiteInitializeOverride { SQLITE_NOMEM }

        let thrown = Migrator.$sqliteInitializeOverride.withValue(seam) { linkedEngineError() }
        #expect(thrown as? Migrator.MigrationError == refusal(SQLITE_NOMEM), "thrown: \(describeThrown(thrown, ifNone: "no error"))")
    }

    /// The manifest check opens its in-memory connection through `sqliteOpenV2`. The refusal reaches
    /// `encryptedEstate(in:)` unchanged and is not reported as an unreadable manifest.
    @Test("T7: the manifest check is refused unchanged when SQLite did not initialise")
    func t7ManifestCheckRoutesThroughTheRefusal() throws {
        let dir = try makeScratchDirectory(prefix: "ee-sqlite-init")
        defer { try? FileManager.default.removeItem(at: dir) }
        try encryptedManifest().write(to: dir.appendingPathComponent("estate.json"))
        let seam = Migrator.SQLiteInitializeOverride { SQLITE_NOMEM }

        let thrown = Migrator.$sqliteInitializeOverride.withValue(seam) {
            encryptedEstateError(in: dir)
        }
        #expect(thrown as? Migrator.MigrationError == refusal(SQLITE_NOMEM), "thrown: \(describeThrown(thrown, ifNone: "no error"))")
    }
}
