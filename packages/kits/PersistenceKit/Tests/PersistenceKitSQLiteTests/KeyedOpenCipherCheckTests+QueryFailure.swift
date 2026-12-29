// KeyedOpenCipherCheckTests+QueryFailure.swift
// KeyedOpenCipherCheckTests: V9, the failed cipher-status query.

import Foundation
import Testing
import SQLCipher
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import EstateEncryption

extension KeyedOpenCipherCheckTests {

    // MARK: - V9 failed cipher-status query

    /// V9. A denied cipher-status query reaches EstateEncryption's prepare
    /// failure, which keyed storage open wraps without changing its text or codes.
    @Test func v9FailedCipherStatusQueryRefusalCarriesTheResultCodes() async throws {
        let dir = try PersistenceScratchDirectory.directory("v9-query-failure")
        let url = dir.appendingPathComponent("v9-cipher-status-failure.sqlite")
        let entry: @convention(c) (
            OpaquePointer?, UnsafeMutablePointer<UnsafeMutablePointer<CChar>?>?, UnsafeRawPointer?
        ) -> Int32 = installV9CipherStatusPragmaDenial
        let erased = unsafeBitCast(entry, to: (@convention(c) () -> Void).self)
        // Record initialisation before auto-extension registration can initialise SQLite implicitly.
        _ = EstateEncryptionMigrator.sqliteInitializeResult
        try #require(sqlite3_auto_extension(erased) == SQLITE_OK)
        defer { sqlite3_cancel_auto_extension(erased) }

        // No cipher-status override: the real query must reach the authorizer.
        // Retain an unexpectedly opened storage until after the no-write checks.
        var opened: SQLiteStorage?
        #expect(throws: StorageError.backendError(underlying:
            "estate encryption cipher status failed: not authorized; rc=23 extended=23")) {
            opened = try SQLiteStorage(configuration: keyedConfiguration(url))
        }
        #expect((fileBytes(url) ?? 0) == 0, "no estate page is written: the file is absent or empty")
        #expect(!FileManager.default.fileExists(atPath: url.path + "-wal"),
                "no WAL sidecar is created before the check passes")
        await opened?.close()
    }
}
