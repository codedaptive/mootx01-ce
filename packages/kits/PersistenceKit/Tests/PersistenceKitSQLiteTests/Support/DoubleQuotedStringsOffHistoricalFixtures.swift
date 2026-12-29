// DoubleQuotedStringsOffHistoricalFixtures.swift
// DoubleQuotedStringsOffTests setup: the S-152 stored DDL, fixture variants and the routed-reopen probe.

import Testing
import Foundation
import CryptoKit
import PersistenceKit
import PersistenceKitTestSupport
import PersistenceKitSQLiteConfig
@testable import PersistenceKitSQLite
import SQLCipher

extension DoubleQuotedStringsOffTests {

    /// The index DDL a fixture stores, byte for byte. Matches the Rust probe's `STORED_CHRONO_DDL`.
    private static let storedChronoDDL = #"CREATE INDEX "_storagekit_audit_chrono" ON "_storagekit_audit" ("physical_time", "logical_count", "node_id")"#
    /// The row chronological index DDL a fixture stores. Matches the Rust probe's `STORED_ROW_CHRONO_DDL`.
    private static let storedRowChronoDDL = #"CREATE INDEX "_storagekit_audit_row_chrono" ON "_storagekit_audit" ("row_id", "physical_time", "logical_count", "node_id")"#

    /// The fixture variants, in the number order of `Tests/Conformance/historical_flat_fixtures.sql`.
    static let historicalVariants = [
        "HIST_SWIFT", "HIST_RUST", "SENTINEL", "SENTINEL_ZERO", "STALE_ROW",
        "STALE_CHRONO", "OLD_SHAPE", "SENTINEL_RUST", "STALE_ROW_RUST",
    ]

    /// Opens a copy through the production routed open, `SQLiteOpen.sqliteOpenV2`, which turns DQS off before
    /// any statement runs. The caller closes the handle.
    private static func routedReopen(_ url: URL) throws -> OpaquePointer {
        var handle: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(url.path, &handle, SQLITE_OPEN_READWRITE, nil)
        try #require(rc == SQLITE_OK, "routed reopen failed with \(rc)")
        return try #require(handle, "routed reopen returned no handle")
    }

    /// The first column of the first row `sql` returns, as text. The statement is finalized before this returns.
    private static func scalarText(_ handle: OpaquePointer, _ sql: String) throws -> String {
        var stmt: OpaquePointer?
        let rc = sqlite3_prepare_v2(handle, sql, -1, &stmt, nil)
        try #require(rc == SQLITE_OK, "prepare failed (\(rc)): \(String(cString: sqlite3_errmsg(handle))) in \(sql)")
        defer { sqlite3_finalize(stmt) }
        let step = sqlite3_step(stmt)
        try #require(step == SQLITE_ROW, "\(sql) returned no row (\(step)): \(String(cString: sqlite3_errmsg(handle)))")
        guard let text = sqlite3_column_text(stmt, 0) else { return "" }
        return String(cString: text)
    }

    /// Runs one statement and fails the test if SQLite refuses it.
    private static func execOK(_ handle: OpaquePointer, _ sql: String) throws {
        let rc = sqlite3_exec(handle, sql, nil, nil, nil)
        try #require(rc == SQLITE_OK, "\(sql) failed (\(rc)): \(String(cString: sqlite3_errmsg(handle)))")
    }

    /// Requires the DQS settings of a handle to be both off.
    private static func requireDQSOff(_ handle: OpaquePointer, _ when: String) throws {
        var dml: Int32 = -1
        var ddl: Int32 = -1
        // The inout call sits outside #require so the macro never captures &dml or &ddl.
        let rc = persistencekit_sqlite_read_dqs(handle, &dml, &ddl)
        try #require(rc == SQLITE_OK, "reading the DQS state failed at \(when)")
        try #require(dml == 0 && ddl == 0, "DQS must be off at \(when); it reports dml=\(dml) ddl=\(ddl)")
    }

    /// The linked engine's version, source ID and cipher, the identity the S-152 proof reports.
    private static func engineIdentity(_ handle: OpaquePointer) throws -> String {
        let sqlite = String(cString: sqlite3_libversion())
        let source = String(cString: sqlite3_sourceid())
        let cipher = try scalarText(handle, "PRAGMA cipher_version")
        return "sqlite_version=\(sqlite) sqlite_source_id=\(source) cipher_version=\(cipher)"
    }

    /// The S-152 premise on the Swift linked engine, with the same steps and expectations as the Rust probe. The
    /// copy was written with DQS on. The routed reopen runs first, then schema reload, stored DDL, reads, a write,
    /// integrity_check, REINDEX and a second integrity_check. `mismatchBeforeReindex` marks the stale-completed
    /// index, whose literal entries disagree with the rows: integrity_check must report that, and it is the expected state.
    static func s152RoutedReopen(variant: String, expectedRows: Int, mismatchBeforeReindex: Bool) throws {
        let url = try copyFixture(variant)
        let handle = try routedReopen(url)
        defer { sqlite3_close(handle) }
        try requireDQSOff(handle, "the fresh routed reopen")
        print("S-152 Swift linked engine: \(try engineIdentity(handle))")

        let objects = Int(try scalarText(handle, "SELECT COUNT(*) FROM sqlite_master")) ?? -1
        #expect(objects >= 3, "the schema must reload with its tables and indices; got \(objects) objects")

        let storedChrono = try scalarText(handle, "SELECT sql FROM sqlite_master WHERE type = 'index' AND name = '_storagekit_audit_chrono'")
        #expect(storedChrono == Self.storedChronoDDL, "the stored DDL of the chronological index is retained byte for byte")
        let storedRow = try scalarText(handle, "SELECT sql FROM sqlite_master WHERE type = 'index' AND name = '_storagekit_audit_row_chrono'")
        #expect(storedRow == Self.storedRowChronoDDL, "the stored DDL of the row chronological index is retained byte for byte")

        let rows = Int(try scalarText(handle, #"SELECT COUNT(*) FROM "_storagekit_audit""#)) ?? -1
        #expect(rows == expectedRows, "the fixture holds \(expectedRows) rows; got \(rows)")
        let throughIndex = Int(try scalarText(handle, #"SELECT COUNT(*) FROM "_storagekit_audit" INDEXED BY "_storagekit_audit_chrono""#)) ?? -1
        #expect(throughIndex == expectedRows, "the index read sees the same rows; got \(throughIndex)")

        try execOK(handle, #"INSERT INTO "_storagekit_audit" ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor") VALUES ('premise-write', 0, 'estate', 'premise', 'insert', 0, 0, 0, 0, 0, 'tester')"#)
        #expect(sqlite3_changes(handle) == 1, "the insert with DQS off writes one row")
        try execOK(handle, #"UPDATE "_storagekit_audit" SET "actor" = 'premise' WHERE rowid = (SELECT MIN(rowid) FROM "_storagekit_audit")"#)
        #expect(sqlite3_changes(handle) == 1, "the update with DQS off changes one row")

        let before = try scalarText(handle, "PRAGMA integrity_check")
        print("S-152 Swift integrity_check before REINDEX: \(before)")
        if mismatchBeforeReindex {
            #expect(before != "ok", "a stale-completed index must report its mismatch; a pass here would mean the stale entries were not read")
        } else {
            #expect(before == "ok", "an index that agrees with its table passes integrity_check; got \(before)")
        }

        try execOK(handle, #"REINDEX "_storagekit_audit_chrono"; REINDEX "_storagekit_audit_row_chrono";"#)
        let after = try scalarText(handle, "PRAGMA integrity_check")
        #expect(after == "ok", "integrity_check passes after REINDEX; got \(after)")
        let rowsAfter = Int(try scalarText(handle, #"SELECT COUNT(*) FROM "_storagekit_audit""#)) ?? -1
        #expect(rowsAfter == expectedRows + 1, "the write is visible after REINDEX; got \(rowsAfter)")

        try requireDQSOff(handle, "after the premise probe")
    }
}
