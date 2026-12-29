import Foundation
import PersistenceKitSQLite
import SQLite3
import Testing

extension ProviderTrainOwedTests {
    enum Row: CaseIterable {
        case pending, claimed, done, none, anyFingerprint, queueOpenFailure, queueReadFailure
    }

    func renameQueueTable(_ url: URL, sql: String) throws {
        var db: OpaquePointer?
        let status = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE, nil)
        defer { sqlite3_close(db) }
        try #require(status == SQLITE_OK)
        sqlite3_busy_timeout(db, 5_000)
        try #require(sqlite3_exec(db, sql, nil, nil, nil) == SQLITE_OK)
    }
}
