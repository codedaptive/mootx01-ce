// UpgradeTablelessFileRefusalTests.swift
//
// The upgrade's schema step refuses a non-empty SQLite file with no tables as not
// an estate, and writes no table, format stamp or ledger row into it (S-513, S-518).

#if os(macOS)
import Foundation
import Testing
import GeniusLocusKit
// The C declarations only; the database is opened through `SQLiteOpen`.
import PersistenceKitSQLite
import SQLite3
@testable import mootx01

/// Runs the schema step (`UpgradeCommand.performEstateStep(.schema, …)`) on a real
/// SQLite file that holds a database header and no table. Only a zero-length file is
/// a new database, so this file is neither new nor an estate: the step throws
/// `StepRefusal.notAnEstate`, and afterwards the file still holds no table, so no
/// `glk_estate_format` row and no `_storagekit_migrations` (LocusKit ledger) row.
/// It does not compare bytes: the step's raw SQLite open sets the WAL pragma, which
/// is connection setup, not an estate write (S-518). The Rust twin is
/// `rust/tests/integration/upgrade_tableless_file_refusal.rs`.
/// Integration kind: it opens a real SQLite file under a temporary directory.
@Suite("Upgrade schema step: a non-empty file with no tables is not an estate", .sharesProcessEnvironment, .quietOutput)
struct UpgradeTablelessFileRefusalTests {

    struct RawSQLFailure: Error, CustomStringConvertible {
        let description: String
    }

    /// Opens `url` read-write (creating it) on a raw handle, runs `sql`, and closes it.
    private static func rawExecute(_ url: URL, _ sql: String) throws {
        var db: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        // sqlite3_close accepts nil, so the handle is closed even when the open failed.
        defer { sqlite3_close(db) }
        guard rc == SQLITE_OK, let handle = db else {
            throw RawSQLFailure(description: "sqlite3_open_v2 returned \(rc)")
        }
        guard sqlite3_exec(handle, sql, nil, nil, nil) == SQLITE_OK else {
            throw RawSQLFailure(description: String(cString: sqlite3_errmsg(handle)))
        }
    }

    /// The names of every table in the file at `url`, read on a read-only raw handle.
    private static func tableNames(_ url: URL) throws -> [String] {
        var db: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil)
        defer { sqlite3_close(db) }
        guard rc == SQLITE_OK, let handle = db else {
            throw RawSQLFailure(description: "sqlite3_open_v2 returned \(rc)")
        }
        var statement: OpaquePointer?
        guard sqlite3_prepare_v2(handle, "SELECT name FROM sqlite_master WHERE type = 'table'", -1,
                                 &statement, nil) == SQLITE_OK else {
            throw RawSQLFailure(description: String(cString: sqlite3_errmsg(handle)))
        }
        defer { sqlite3_finalize(statement) }
        var names: [String] = []
        while sqlite3_step(statement) == SQLITE_ROW {
            names.append(String(cString: sqlite3_column_text(statement, 0)))
        }
        return names
    }

    @Test("the schema step refuses a non-empty SQLite file with no tables, and leaves it with no table, no format row and no ledger row")
    func schemaStepRefusesANonEmptyFileWithNoTables() async throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("upgrade-tableless-\(UUID().uuidString)", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let home = root.appendingPathComponent("home", isDirectory: true)
        let directory = root.appendingPathComponent("estates/tableless", isDirectory: true)
        try FileManager.default.createDirectory(at: home, withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let record = EstateRecord(name: "tableless", directory: directory, kind: .transient)

        // Setting user_version writes the database header: a non-empty file, no table.
        try Self.rawExecute(record.databaseURL, "PRAGMA user_version = 7")
        let size = try FileManager.default.attributesOfItem(atPath: record.databaseURL.path)[.size] as? Int
        try #require((size ?? 0) > 0, "setup: the file is not empty")
        try #require(try Self.tableNames(record.databaseURL).isEmpty, "setup: the file holds no table")

        let command = try UpgradeCommand.parse(["--backfill-only", "--db", directory.path])
        await #expect(throws: UpgradeCommand.StepRefusal.notAnEstate) {
            try await command.performEstateStep(.schema, route: .estateOnly, estate: record,
                home: home, provideKey: nil, now: Date(timeIntervalSince1970: 1_800_000_000))
        }

        let tables = try Self.tableNames(record.databaseURL)
        #expect(tables.isEmpty, "a refused file is given no table: \(tables)")
        #expect(!tables.contains("glk_estate_format"), "no format row: the format table is absent")
        #expect(!tables.contains("_storagekit_migrations"), "no LocusKit ledger row: the ledger table is absent")
    }
}
#endif
