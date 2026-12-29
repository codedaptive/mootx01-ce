import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SQLCipher

public func makeRawReserveEstate(
    at url: URL, rowCount: Int = 5, owner: OwnerCredentials, now: Date
) async throws {
    try withRawDatabase(at: url) { db in
        var reserve: Int32 = 12
        let rc = sqlite3_file_control(db, nil, SQLITE_FCNTL_RESERVE_BYTES, &reserve)
        guard rc == SQLITE_OK else {
            throw RawReserveFixtureError.rawSQLiteFailed("SQLITE_FCNTL_RESERVE_BYTES rc=\(rc)")
        }
        try execute(db, "PRAGMA journal_mode = WAL;")
    }

    let storage = try SQLiteStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
    do {
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
    } catch {
        await storage.close()
        throw error
    }
    await storage.close()

    try withRawDatabase(at: url) { db in
        try execute(db, "CREATE TABLE fixture_rows (id INTEGER PRIMARY KEY, value TEXT NOT NULL);")
        for i in 0..<rowCount {
            try execute(db, "INSERT INTO fixture_rows (value) VALUES ('row\(i)');")
        }
        try execute(db, "PRAGMA wal_checkpoint(TRUNCATE);")
    }
}

private func withRawDatabase(at url: URL, _ body: (OpaquePointer) throws -> Void) throws {
    var db: OpaquePointer?
    let rc = try SQLiteOpen.sqliteOpenV2(
        url.path, &db,
        SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE | SQLITE_OPEN_FULLMUTEX,
        nil)
    defer { sqlite3_close_v2(db) }
    guard rc == SQLITE_OK, let db else {
        throw RawReserveFixtureError.rawSQLiteFailed("open rc=\(rc)")
    }
    try body(db)
}

private func execute(_ db: OpaquePointer, _ sql: String) throws {
    let rc = sqlite3_exec(db, sql, nil, nil, nil)
    guard rc == SQLITE_OK else {
        throw RawReserveFixtureError.rawSQLiteFailed("\(sql) rc=\(rc) \(String(cString: sqlite3_errmsg(db)))")
    }
}

enum RawReserveFixtureError: Error {
    case rawSQLiteFailed(String)
}
