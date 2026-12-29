import EstateEncryption
import Foundation
import SQLCipher
import Testing

private typealias Migrator = EstateEncryptionMigrator

/// A plaintext SQLite database at `url` holding the four tables the verification gate counts
/// (`drawers`, `kg_facts`, `tunnels`, `recall_trace`), three rows each. Opened with no key through
/// `EstateEncryptionMigrator.sqliteOpenV2`, the guarded open that refuses every open after a
/// failed `sqlite3_initialize`. Statements are issued via the SQLCipher C API, independent of
/// `EstateEncryptionMigrator.openRaw`'s keying and the library's identifier quoting. SQLite's
/// default journal mode leaves no `-wal` or `-shm` beside it once it is closed, so the bytes read
/// back are the file's.
public func makePlaintextEstate(at url: URL) throws {
    var handle: OpaquePointer?
    let rc = try Migrator.sqliteOpenV2(url.path, &handle, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
    defer { sqlite3_close_v2(handle) }
    try #require(rc == SQLITE_OK)
    for table in ["drawers", "kg_facts", "tunnels", "recall_trace"] {
        let sql = "CREATE TABLE \(table) (id INTEGER PRIMARY KEY, body TEXT); "
            + "INSERT INTO \(table) (body) VALUES ('a'), ('b'), ('c');"
        try #require(sqlite3_exec(handle, sql, nil, nil, nil) == SQLITE_OK)
    }
}
