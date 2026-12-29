// FormatStampFixture+RawSQLite.swift
//
// FormatStampFixture's raw SQLite edits and reads of an estate database.

#if os(macOS)
import Foundation
import SQLite3
import Testing
@_spi(Testing) import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import MootEstateOpen
@testable import MootInstallerCore
import PersistenceKit
import PersistenceKitSQLite
@testable import mootx01

extension FormatStampFixture {

    /// Rewrite the singleton format row to `version` with raw SQLite, checkpoint the
    /// WAL into the main file, and close the connection. The sidecars are checked
    /// gone afterwards, so the main file holds the whole edit.
    static func restamp(_ record: EstateRecord, to version: EstateFormatVersion) throws {
        try withRawConnection(record.databaseURL) { (db: OpaquePointer) throws -> Void in
            try execute(db, "UPDATE glk_estate_format SET major = \(version.major), minor = \(version.minor) WHERE id = 'estate-format'")
            guard sqlite3_changes(db) == 1 else {
                throw FormatStampFixtureError("the singleton format row is missing in \(record.databaseURL.path)")
            }
            try execute(db, "PRAGMA wal_checkpoint(TRUNCATE)")
        }
        try requireNoSidecars(record.directory, "after the stamp edit")
    }

    /// The first column of the first row `sql` returns. Nil when no row comes back or
    /// the statement cannot run, for example because the table is absent.
    ///
    /// The connection is opened read-write, so the open does not depend on the state of
    /// the WAL sidecars. The statement only reads.
    static func rawValue(_ record: EstateRecord, _ sql: String) throws -> String? {
        try withRawConnection(record.databaseURL) { (db: OpaquePointer) throws -> String? in
            var statement: OpaquePointer?
            defer { sqlite3_finalize(statement) }
            guard sqlite3_prepare_v2(db, sql, -1, &statement, nil) == SQLITE_OK, let row = statement else {
                return nil
            }
            guard sqlite3_step(row) == SQLITE_ROW, let text = sqlite3_column_text(row, 0) else {
                return nil
            }
            return String(cString: UnsafeRawPointer(text).assumingMemoryBound(to: CChar.self))
        }
    }

    /// Open `url` through PersistenceKit's init-once entry point and run `body` on the
    /// connection. The connection closes when `body` returns or throws.
    private static func withRawConnection<T>(_ url: URL, _ body: (OpaquePointer) throws -> T) throws -> T {
        var connection: OpaquePointer?
        let code = try SQLiteOpen.sqliteOpenV2(url.path, &connection, SQLITE_OPEN_READWRITE, nil)
        defer { sqlite3_close_v2(connection) }
        guard code == SQLITE_OK, let db = connection else {
            throw FormatStampFixtureError("cannot open \(url.path) through SQLite: code \(code)")
        }
        return try body(db)
    }

    /// Run one statement with no result rows. The SQL is a test constant, never input.
    private static func execute(_ db: OpaquePointer, _ sql: String) throws {
        var message: UnsafeMutablePointer<CChar>?
        let code = sqlite3_exec(db, sql, nil, nil, &message)
        defer { sqlite3_free(message) }
        guard code == SQLITE_OK else {
            let detail = message.map { String(cString: $0) } ?? "code \(code)"
            throw FormatStampFixtureError("\(sql): \(detail)")
        }
    }
}

#endif
