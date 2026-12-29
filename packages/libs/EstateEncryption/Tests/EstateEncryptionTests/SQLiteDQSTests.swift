// SQLiteDQSTests.swift
//
// S-74: every connection `EstateEncryptionMigrator.sqliteOpenV2` opens has double-quoted
// string literals off in both DML and DDL. The setting is applied after a successful open and before
// the handle is returned. All vectors drive the public entry point. D5-D7 use an internal,
// task-scoped configuration fault and close-result observer, never a public fault API.
//
// D1-D3 and D5-D7 each run on three opens: one in-memory connection and two fresh files.
// D4 uses a path with a missing parent to exercise an ordinary open failure.
//
// D1 and D2 are the refusals. The vendored SQLCipher build does not set SQLITE_DQS, so SQLite's
// default applies and both modes start on. With a mode on, a double-quoted name that no column
// answers is read as a string literal. With the mode off it is an identifier, and the refusal is
// an unknown-column diagnostic with a single-quote hint. D1 probes DML with a SELECT.
// D2 probes DDL with a CHECK constraint on
// CREATE TABLE, which SQLite resolves when the table is created. A DEFAULT clause is not the DDL
// probe: SQLite's grammar reads a double-quoted DEFAULT value as a string literal whatever the
// setting, so a DEFAULT probe would pass with DQS on or off.
//
// D3 keeps ordinary SQL working: single-quoted values and double-quoted identifiers insert and read
// back the same data. D4 keeps the ordinary open failure: a path SQLite cannot open returns
// SQLITE_CANTOPEN and creates nothing.
//
// D1-D4 are public-behavior probes: SQL run on the routed connection, and an ordinary open failure.
// They never read the configuration's reported value. D5 and D6 are fault and readback vectors on
// each leg, through the fixed-arity C entry point: D5 sends an unsupported operation in place of
// the leg's call, and D6 runs the real call and then reports the setting as still enabled. Each
// observes the real sqlite3_close result. D7 proves initialisation refusal precedes both
// configuration and close.
//
// Run through make:
//
//   make test-one DIR=packages/libs/EstateEncryption SWIFT_TEST_ARGS='--filter SQLiteDQSTests'
//
// Every test works in a fresh temporary directory and removes it on exit, pass or fail. Each
// connection is closed when its loop iteration or test ends.

@testable import EstateEncryption
import EstateEncryptionSQLiteConfig
import Foundation
import SQLCipher
import Synchronization
import Testing

private typealias Migrator = EstateEncryptionMigrator

/// One open a vector runs. `label` names it in a failure message.
private struct DQSOpenCase {
    let label: String
    let path: String
}

/// The three opens every vector runs: an in-memory connection and two fresh files in `directory`.
private func dqsOpenCases(in directory: URL) -> [DQSOpenCase] {
    [
        DQSOpenCase(label: "memory", path: ":memory:"),
        DQSOpenCase(label: "file one", path: directory.appendingPathComponent("one.sqlite").path),
        DQSOpenCase(label: "file two", path: directory.appendingPathComponent("two.sqlite").path),
    ]
}

/// A fresh temporary directory for one test. The caller removes it.
private func makeDQSScratchDirectory() throws -> URL {
    let dir = FileManager.default.temporaryDirectory
        .appendingPathComponent("ee-sqlite-dqs-\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
    return dir
}

/// Runs `sql` with `sqlite3_exec` and no callback. Returns the result code and SQLite's error text,
/// or nil when SQLite reports none.
private func runDQSSQL(_ handle: OpaquePointer?, _ sql: String) -> (rc: Int32, message: String?) {
    var errmsg: UnsafeMutablePointer<CChar>?
    let rc = sqlite3_exec(handle, sql, nil, nil, &errmsg)
    let message = errmsg.map { String(cString: $0) }
    sqlite3_free(errmsg)
    return (rc, message)
}

/// The first column of the first row `sql` returns, as an integer. Fails the test when there is no row.
private func dqsScalarInteger(_ handle: OpaquePointer?, _ sql: String) throws -> Int64 {
    var statement: OpaquePointer?
    try #require(sqlite3_prepare_v2(handle, sql, -1, &statement, nil) == SQLITE_OK)
    defer { sqlite3_finalize(statement) }
    try #require(sqlite3_step(statement) == SQLITE_ROW)
    return sqlite3_column_int64(statement, 0)
}

/// The text of `column` in the current row, read as UTF-8.
private func dqsColumnText(_ statement: OpaquePointer?, _ column: Int32) -> String? {
    guard let text = sqlite3_column_text(statement, column) else { return nil }
    // SQLite requires the byte count to be read after the text pointer.
    let count = Int(sqlite3_column_bytes(statement, column))
    return String(decoding: UnsafeRawBufferPointer(start: text, count: count), as: UTF8.self)
}

@Suite("SQLite DQS off on routed opens")
struct SQLiteDQSTests {

    /// D1. A SELECT of a double-quoted name that no column answers is refused on every open. The
    /// refusal names the unresolved column and recommends single quotes for a string literal.
    @Test("D1: SELECT of a double-quoted name is refused on every routed open")
    func d1SelectRefusesDoubleQuotedName() throws {
        let dir = try makeDQSScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        for openCase in dqsOpenCases(in: dir) {
            var handle: OpaquePointer?
            defer { sqlite3_close_v2(handle) }
            let rc = try Migrator.sqliteOpenV2(openCase.path, &handle, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
            try #require(rc == SQLITE_OK, "\(openCase.label): open returned rc \(rc)")
            let result = runDQSSQL(handle, #"SELECT "dqs_probe";"#)
            #expect(
                result.rc == SQLITE_ERROR && result.message == #"no such column: "dqs_probe" - should this be a string literal in single-quotes?"#,
                "\(openCase.label): rc \(result.rc), message \(result.message ?? "none")")
        }
    }

    /// D2. A CHECK constraint that names a double-quoted string is refused when the table is created,
    /// on every open, and the refused statement leaves no table. The DDL setting decides the
    /// constraint at that point, so it reports the same unknown-column diagnostic as D1.
    @Test("D2: a CHECK constraint naming a double-quoted string is refused on every routed open")
    func d2CreateRefusesDoubleQuotedNameInCheck() throws {
        let dir = try makeDQSScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        for openCase in dqsOpenCases(in: dir) {
            var handle: OpaquePointer?
            defer { sqlite3_close_v2(handle) }
            let rc = try Migrator.sqliteOpenV2(openCase.path, &handle, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
            try #require(rc == SQLITE_OK, "\(openCase.label): open returned rc \(rc)")
            let result = runDQSSQL(handle, #"CREATE TABLE dqs_check (a, CHECK (a = "dqs_probe"));"#)
            #expect(
                result.rc == SQLITE_ERROR && result.message == #"no such column: "dqs_probe" - should this be a string literal in single-quotes?"#,
                "\(openCase.label): rc \(result.rc), message \(result.message ?? "none")")
            let tables = try dqsScalarInteger(
                handle, "SELECT count(*) FROM sqlite_master WHERE name = 'dqs_check';")
            #expect(tables == 0, "\(openCase.label): the refused CREATE left \(tables) table(s)")
        }
    }

    /// D3. With the setting off, ordinary SQL still works. A single-quoted value and double-quoted
    /// table and column identifiers insert, and read back the same row, on every open.
    @Test("D3: single-quoted values and quoted identifiers still insert and read back on every routed open")
    func d3OrdinarySQLStillWorks() throws {
        let dir = try makeDQSScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        for openCase in dqsOpenCases(in: dir) {
            var handle: OpaquePointer?
            defer { sqlite3_close_v2(handle) }
            let rc = try Migrator.sqliteOpenV2(openCase.path, &handle, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
            try #require(rc == SQLITE_OK, "\(openCase.label): open returned rc \(rc)")

            let created = runDQSSQL(
                handle, #"CREATE TABLE "quoted table" ("quoted column" TEXT, "quoted number" INTEGER);"#)
            try #require(
                created.rc == SQLITE_OK,
                "\(openCase.label): CREATE rc \(created.rc), message \(created.message ?? "none")")

            let inserted = runDQSSQL(
                handle, #"INSERT INTO "quoted table" ("quoted column", "quoted number") VALUES ('single-quoted', 7);"#)
            try #require(
                inserted.rc == SQLITE_OK,
                "\(openCase.label): INSERT rc \(inserted.rc), message \(inserted.message ?? "none")")

            var statement: OpaquePointer?
            defer { sqlite3_finalize(statement) }
            try #require(
                sqlite3_prepare_v2(
                    handle,
                    #"SELECT "quoted column", "quoted number" FROM "quoted table" WHERE "quoted column" = 'single-quoted';"#,
                    -1, &statement, nil) == SQLITE_OK,
                "\(openCase.label): the SELECT did not prepare")
            try #require(sqlite3_step(statement) == SQLITE_ROW, "\(openCase.label): the SELECT returned no row")
            #expect(dqsColumnText(statement, 0) == "single-quoted", "\(openCase.label): the text column")
            #expect(sqlite3_column_int64(statement, 1) == 7, "\(openCase.label): the integer column")
            #expect(sqlite3_step(statement) == SQLITE_DONE, "\(openCase.label): the SELECT returned more than one row")
        }
    }

    /// Each configuration leg must reject a real engine error and release its new connection.
    /// An unsupported db_config operation produces the failure without invalidating the handle.
    @Test("D5: configuration failure closes and returns no connection", arguments: [SQLITE_DBCONFIG_DQS_DML, SQLITE_DBCONFIG_DQS_DDL])
    func d5ConfigurationFailureCloses(_ failedOperation: Int32) throws {
        try checkConfigurationRefusal(failedOperation, effectiveMismatch: false)
    }

    /// SQLITE_OK alone is insufficient: a setting still enabled must also fail closed.
    @Test("D6: an enabled effective value closes and returns no connection", arguments: [SQLITE_DBCONFIG_DQS_DML, SQLITE_DBCONFIG_DQS_DDL])
    func d6EffectiveValueMismatchCloses(_ failedOperation: Int32) throws {
        try checkConfigurationRefusal(failedOperation, effectiveMismatch: true)
    }

    private func checkConfigurationRefusal(_ failedOperation: Int32, effectiveMismatch: Bool) throws {
        let dir = try makeDQSScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        for openCase in dqsOpenCases(in: dir) {
            let calls = Mutex<[Int32]>([])
            let closes = Mutex<[Int32]>([])
            let seam = Migrator.SQLiteDQSOverride(
                configure: { db, operation, effective in
                    calls.withLock { $0.append(operation) }
                    if operation == failedOperation {
                        if effectiveMismatch {
                            let rc = ee_sqlite_disable_dqs(db, operation, &effective)
                            effective = 1
                            return rc
                        }
                        return ee_sqlite_disable_dqs(db, -1, &effective)
                    }
                    return ee_sqlite_disable_dqs(db, operation, &effective)
                },
                didClose: { rc in closes.withLock { $0.append(rc) } })
            var handle: OpaquePointer?
            // No close by the caller: the wrapper owns configuration-failure cleanup.
            let rc = try Migrator.$sqliteDQSOverride.withValue(seam) {
                try Migrator.sqliteOpenV2(openCase.path, &handle, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
            }
            #expect(rc == SQLITE_ERROR, "\(openCase.label): rc \(rc)")
            #expect(handle == nil)
            #expect(closes.withLock { $0 } == [SQLITE_OK])
            let expected = failedOperation == SQLITE_DBCONFIG_DQS_DML
                ? [SQLITE_DBCONFIG_DQS_DML] : [SQLITE_DBCONFIG_DQS_DML, SQLITE_DBCONFIG_DQS_DDL]
            #expect(calls.withLock { $0 } == expected)
        }
    }

    /// Initialisation refusal must precede opening and either configuration leg.
    @Test("D7: initialisation refusal never configures or closes a connection")
    func d7InitialisationRefusesBeforeConfiguration() throws {
        let calls = Mutex<[Int32]>([])
        let closes = Mutex<[Int32]>([])
        let seam = Migrator.SQLiteDQSOverride(
            configure: { _, operation, _ in
                calls.withLock { $0.append(operation) }
                return SQLITE_ERROR
            },
            didClose: { rc in closes.withLock { $0.append(rc) } })
        let dir = try makeDQSScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        for openCase in dqsOpenCases(in: dir) {
            var handle: OpaquePointer?
            try Migrator.$sqliteDQSOverride.withValue(seam) {
                try Migrator.$sqliteInitializeOverride.withValue(Migrator.SQLiteInitializeOverride { SQLITE_NOMEM }) {
                    #expect(throws: Migrator.MigrationError.sqliteInitializeFailed(rc: SQLITE_NOMEM)) {
                        try Migrator.sqliteOpenV2(openCase.path, &handle, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
                    }
                }
            }
            #expect(handle == nil)
            if openCase.path != ":memory:" {
                #expect(!FileManager.default.fileExists(atPath: openCase.path))
            }
        }
        #expect(calls.withLock { $0.isEmpty })
        #expect(closes.withLock { $0.isEmpty })
    }

    /// D4. An open that SQLite cannot make returns SQLITE_CANTOPEN and creates nothing. The parent
    /// directory does not exist and the flags do not create it. The handle the call returns is closed
    /// by the test, as the caller owns it.
    @Test("D4: an ordinary open failure returns SQLITE_CANTOPEN and creates nothing")
    func d4OrdinaryOpenFailureIsUnchanged() throws {
        let dir = try makeDQSScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let path = dir.appendingPathComponent("no-such-directory/estate.sqlite").path
        var handle: OpaquePointer?
        defer { sqlite3_close_v2(handle) }
        let rc = try Migrator.sqliteOpenV2(path, &handle, SQLITE_OPEN_READWRITE, nil)
        #expect(rc == SQLITE_CANTOPEN, "rc \(rc)")
        #expect(!FileManager.default.fileExists(atPath: path), "a failed open created \(path)")
    }
}
