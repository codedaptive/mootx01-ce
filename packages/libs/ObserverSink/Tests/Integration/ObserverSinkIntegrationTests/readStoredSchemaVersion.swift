import Foundation
import SQLCipher

func readStoredSchemaVersion(at url: URL, kitID: String = "ObserverSink") throws -> Int32? {
    let db = try openGatedRawConnection(url.path)
    defer { sqlite3_close(db) }
    var stmt: OpaquePointer?
    defer { sqlite3_finalize(stmt) }
    let escapedKitID = kitID.replacingOccurrences(of: "'", with: "''")
    let sql = "SELECT version FROM \"_storagekit_migrations\" WHERE kit_id = '\(escapedKitID)'"
    guard sqlite3_prepare_v2(db, sql, -1, &stmt, nil) == SQLITE_OK else {
        throw StatsStoreTestError.seedFailed("migration version query failed to prepare")
    }
    guard sqlite3_step(stmt) == SQLITE_ROW else { return nil }
    return sqlite3_column_int(stmt, 0)
}
