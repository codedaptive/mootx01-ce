// TableNameRegistrationFixtures.swift
// TableNameRegistrationTests setup: storages, table declarations, raw catalog reads and the refusal check.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

extension TableNameRegistrationTests {

    /// A SQLite estate at `url`, not yet opened.
    func makeStorage(_ url: URL) throws -> SQLiteStorage {
        try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5)))
    }

    /// A valid one-column table. The cases use it for a table that must not
    /// appear after a refusal, and for one that must survive it.
    func table(_ name: String) -> TableDeclaration {
        TableDeclaration(name: name, columns: [.text("id")], primaryKey: ["id"])
    }

    /// Creates the estate at `url` on a valid schema holding one table, `t_ok`,
    /// and closes it, so an openExisting case has a real file to refuse against.
    func seedValidEstate(at url: URL) async throws {
        let storage = try makeStorage(url)
        try await storage.open(schema: SchemaDeclaration(kitID: "RegSeed", version: 1, tables: [table("t_ok")]))
        await storage.close()
    }

    /// The names in sqlite_master of the file at `url`, sorted, read through a
    /// raw connection. A file that was never created holds no tables.
    func tableNames(at url: URL) throws -> [String] {
        guard FileManager.default.fileExists(atPath: url.path) else { return [] }
        var db: OpaquePointer?
        let opened = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE, nil)
        defer { sqlite3_close(db) }
        guard opened == SQLITE_OK else {
            throw StorageError.backendError(underlying: "raw catalog open failed: \(opened)")
        }
        var statement: OpaquePointer?
        let prepared = sqlite3_prepare_v2(
            db, "SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name", -1, &statement, nil)
        defer { sqlite3_finalize(statement) }
        guard prepared == SQLITE_OK else {
            throw StorageError.backendError(underlying: "raw catalog prepare failed: \(prepared)")
        }
        var names: [String] = []
        while sqlite3_step(statement) == SQLITE_ROW {
            names.append(String(cString: sqlite3_column_text(statement, 0)))
        }
        return names
    }

    /// The column names PRAGMA table_info reports for `table` in the file at
    /// `url`, read through a raw connection. A table that does not exist reports
    /// no columns, so an empty result shows the table was never created.
    func columnNames(of table: String, at url: URL) throws -> [String] {
        guard FileManager.default.fileExists(atPath: url.path) else { return [] }
        var db: OpaquePointer?
        let opened = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE, nil)
        defer { sqlite3_close(db) }
        guard opened == SQLITE_OK else {
            throw StorageError.backendError(underlying: "raw catalog open failed: \(opened)")
        }
        var statement: OpaquePointer?
        let prepared = sqlite3_prepare_v2(
            db, "PRAGMA table_info(\(SQLQuoting.identifier(table)))", -1, &statement, nil)
        defer { sqlite3_finalize(statement) }
        guard prepared == SQLITE_OK else {
            throw StorageError.backendError(underlying: "raw catalog prepare failed: \(prepared)")
        }
        var names: [String] = []
        // PRAGMA table_info returns one row per column; column 1 is the name.
        while sqlite3_step(statement) == SQLITE_ROW {
            names.append(String(cString: sqlite3_column_text(statement, 1)))
        }
        return names
    }

    /// Asserts that `body` throws invalidIdentifier naming `name`. The payload
    /// is compared as UTF-8 bytes, so a name the backend normalised before
    /// reporting it fails the case.
    func expectRefused(
        named name: String,
        sourceLocation: SourceLocation = #_sourceLocation,
        _ body: () async throws -> Void
    ) async {
        do {
            try await body()
            Issue.record("the call accepted the name \(Array(name.unicodeScalars))", sourceLocation: sourceLocation)
        } catch StorageError.invalidIdentifier(let reported) {
            #expect(Array(reported.utf8) == Array(name.utf8),
                    "reported \(Array(reported.unicodeScalars)), expected \(Array(name.unicodeScalars))",
                    sourceLocation: sourceLocation)
        } catch {
            Issue.record("expected invalidIdentifier(name: \(name)), got \(error)", sourceLocation: sourceLocation)
        }
    }

    /// A valid table `name` whose columns are `id` followed by `columns`, all
    /// text. Each C2 case varies one identifier and keeps the rest valid.
    func table(_ name: String, columns: [String]) -> TableDeclaration {
        TableDeclaration(
            name: name,
            columns: [ColumnDeclaration.text("id")] + columns.map { ColumnDeclaration.text($0) },
            primaryKey: ["id"])
    }
}
