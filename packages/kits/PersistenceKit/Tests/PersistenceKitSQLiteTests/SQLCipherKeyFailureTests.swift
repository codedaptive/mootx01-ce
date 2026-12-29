import Foundation
import Testing
import SQLCipher
import PersistenceKit
import PersistenceKitTestSupport
@testable import EstateEncryption
@testable import PersistenceKitSQLite

// Registering an extension is process-wide; installing the authorizer is
// restricted to this test's marker files, not concurrent suites' estates.
private func installKeyPragmaDenial(
    _ db: OpaquePointer?,
    _: UnsafeMutablePointer<UnsafeMutablePointer<CChar>?>?,
    _: UnsafeRawPointer?
) -> Int32 {
    guard let path = sqlite3_db_filename(db, "main"),
          String(cString: path).hasSuffix("/key-pragma-failure.sqlite") else {
        return SQLITE_OK
    }
    return sqlite3_set_authorizer(db, { _, action, name, _, _, _ in
        if action == SQLITE_PRAGMA, let name, String(cString: name) == "key" {
            return SQLITE_DENY
        }
        return SQLITE_OK
    }, nil)
}

@Suite("SQLCipher key failure diagnostics", .persistenceScratchDirectory)
struct SQLCipherKeyFailureTests {
    @Test func keyPragmaFailureCarriesResultCodes() throws {
        let dir = try PersistenceScratchDirectory.directory("key-pragma-failure")
        let key = Data(0..<32)
        let keyHex = key.map { String(format: "%02x", $0) }.joined()
        let reopenURL = dir.appendingPathComponent("reopen/key-pragma-failure.sqlite")
        let connection = try SQLiteConnection(url: reopenURL, busyTimeout: 5, keyHex: keyHex)
        defer { connection.close() }

        let entry: @convention(c) (
            OpaquePointer?, UnsafeMutablePointer<UnsafeMutablePointer<CChar>?>?, UnsafeRawPointer?
        ) -> Int32 = installKeyPragmaDenial
        let erased = unsafeBitCast(entry, to: (@convention(c) () -> Void).self)
        // Record initialisation before auto-extension registration can initialise SQLite implicitly.
        _ = EstateEncryptionMigrator.sqliteInitializeResult
        try #require(sqlite3_auto_extension(erased) == SQLITE_OK)
        defer { sqlite3_cancel_auto_extension(erased) }

        func failure(_ body: () throws -> Void) -> String {
            do {
                try body()
                Issue.record("the key pragma must be denied")
            } catch StorageError.backendError(let underlying) {
                return underlying
            } catch {
                Issue.record("expected backendError, got \(error)")
            }
            return ""
        }

        let openURL = dir.appendingPathComponent("open/key-pragma-failure.sqlite")
        let config = EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: openURL, busyTimeout: 5),
            encryptionConfig: .fullDatabase(key: key))
        let openMessage = failure { _ = try SQLiteStorage(configuration: config) }
        #expect(try Data(contentsOf: openURL).isEmpty, "no keyless pages are written")

        let shardURL = dir.appendingPathComponent("shard/key-pragma-failure.sqlite")
        try FileManager.default.createDirectory(at: shardURL.deletingLastPathComponent(), withIntermediateDirectories: true)
        let shardMessage = failure { _ = try SQLiteShard(url: shardURL, configuration: config) }
        #expect(try Data(contentsOf: shardURL).isEmpty, "no keyless shard pages are written")

        let reopenMessage = failure { try connection.reopen() }
        #expect(connection.handle == nil, "a failed reopen leaves the connection closed")
        for message in [openMessage, shardMessage, reopenMessage] {
            #expect(message.contains("PRAGMA key failed:"), "\(message)")
            #expect(message.contains("not authorized"), "\(message)")
            #expect(message.contains("rc=23"), "\(message)")
            #expect(message.contains("extended=23"), "\(message)")
            #expect(!message.contains(keyHex), "the key must not appear in the error")
        }
    }

    // Opening a directory reaches SQLiteOpen.sqliteOpenV2's failed-handle path.
    // Under AddressSanitizer this also detects a second close during deinit.
    @Test func failedOpenReleasesHandleOnce() throws {
        let directory = try PersistenceScratchDirectory.directory("failed-sqlite-open")
        for _ in 0..<16 {
            do {
                _ = try SQLiteConnection(url: directory, busyTimeout: 5)
                Issue.record("a directory must not open as an estate")
            } catch StorageError.backendError(let underlying) {
                #expect(underlying.hasPrefix("sqlite open:"))
            }
        }
    }
}
