import EstateEncryption
import Foundation
import SQLCipher
import Testing

private typealias Migrator = EstateEncryptionMigrator

/// Runs `sql` on an open connection, failing the test when SQLite refuses it.
private func execute(_ db: OpaquePointer?, _ sql: String) throws {
    try #require(sqlite3_exec(db, sql, nil, nil, nil) == SQLITE_OK, "SQL failed on the fixture")
}

/// Creates a database at `url` with no key and runs `sql` in it through the SQLCipher C API. The
/// connection is closed before this returns, so the file holds the statements' effects and no
/// connection is left open.
public func writePlaintext(at url: URL, sql: String) throws {
    var handle: OpaquePointer?
    let rc = try Migrator.sqliteOpenV2(url.path, &handle, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
    defer { sqlite3_close_v2(handle) }
    try #require(rc == SQLITE_OK, "open the fixture at \(url.path)")
    try execute(handle, sql)
}
