import Foundation
import SQLCipher
import Testing

@Suite("SQLCipher product")
struct SQLCipherLinkTests {

    /// Run `sql` and return the first column of the first row as text.
    private func scalar(_ db: OpaquePointer, _ sql: String) -> String? {
        var stmt: OpaquePointer?
        guard sqlite3_prepare_v2(db, sql, -1, &stmt, nil) == SQLITE_OK, let stmt else { return nil }
        defer { sqlite3_finalize(stmt) }
        guard sqlite3_step(stmt) == SQLITE_ROW, let text = sqlite3_column_text(stmt, 0) else { return nil }
        return String(cString: text)
    }

    @Test func theEngineIsSQLCipher() throws {
        var db: OpaquePointer?
        #expect(sqlite3_open(":memory:", &db) == SQLITE_OK)
        let handle = try #require(db)
        defer { sqlite3_close(handle) }
        let version = scalar(handle, "PRAGMA cipher_version")
        #expect(version?.isEmpty == false, "PRAGMA cipher_version answers only on a SQLCipher build")
    }

    @Test func theLinkedEngineIsTheVendoredRelease() throws {
        let vendored = try VendoredEngineVersion.load()
        var db: OpaquePointer?
        #expect(sqlite3_open(":memory:", &db) == SQLITE_OK)
        let handle = try #require(db)
        defer { sqlite3_close(handle) }
        #expect(
            scalar(handle, "PRAGMA cipher_version") == vendored.cipherVersion,
            "PRAGMA cipher_version must equal CIPHER_VERSION_NUMBER and CIPHER_VERSION_BUILD of the vendored sqlite3.c"
        )
        #expect(
            scalar(handle, "select sqlite_version()") == vendored.sqliteVersion,
            "sqlite_version() must equal SQLITE_VERSION of the vendored sqlite3.h"
        )
        #expect(
            sqlite3_libversion_number() == vendored.sqliteVersionNumber,
            "sqlite3_libversion_number() must equal SQLITE_VERSION_NUMBER of the vendored sqlite3.h"
        )
    }

    @Test func aKeyedFileIsNotPlaintext() throws {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("sqlcipher-link-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let url = dir.appendingPathComponent("keyed.sqlite")
        var db: OpaquePointer?
        #expect(sqlite3_open(url.path, &db) == SQLITE_OK)
        let handle = try #require(db)
        #expect(sqlite3_exec(handle, "PRAGMA key = 'link-test'; CREATE TABLE t(x); INSERT INTO t VALUES (1);", nil, nil, nil) == SQLITE_OK)
        sqlite3_close(handle)
        let header = try Data(contentsOf: url).prefix(16)
        #expect(header != Data("SQLite format 3\u{0}".utf8), "the keyed file is encrypted")
    }
}
