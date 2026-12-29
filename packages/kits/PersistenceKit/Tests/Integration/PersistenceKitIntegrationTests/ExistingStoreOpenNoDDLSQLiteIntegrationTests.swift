import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

@Suite(.persistenceScratchDirectory)
struct ExistingStoreOpenNoDDLSQLiteIntegrationTests {
    @Test(arguments: [false, true])
    func openAndMigratePreserveCurrentLayout(missingObjects: Bool) async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let configuration = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0))
        let schema = SchemaDeclaration(kitID: "k", version: 1, tables: [])
        let initial = try SQLiteStorage(configuration: configuration)
        try await initial.open(schema: schema)
        await initial.close()

        var handle: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(url.path, &handle, SQLITE_OPEN_READWRITE, nil)
        defer { sqlite3_close(handle) }
        try #require(rc == SQLITE_OK)
        let db = try #require(handle)
        if missingObjects {
            try #require(sqlite3_exec(db, "DROP TABLE _storagekit_blobs", nil, nil, nil) == SQLITE_OK)
            try #require(sqlite3_exec(db, "DROP INDEX _storagekit_audit_chrono", nil, nil, nil) == SQLITE_OK)
        }
        func catalog() throws -> [[String?]] {
            var statement: OpaquePointer?
            try #require(sqlite3_prepare_v2(db, "SELECT type, name, tbl_name, sql FROM sqlite_master ORDER BY type, name", -1, &statement, nil) == SQLITE_OK)
            defer { sqlite3_finalize(statement) }
            var rows: [[String?]] = []
            var step = sqlite3_step(statement)
            while step == SQLITE_ROW {
                rows.append((0..<sqlite3_column_count(statement)).map { column in
                    sqlite3_column_text(statement, column).map { String(cString: $0) }
                })
                step = sqlite3_step(statement)
            }
            try #require(step == SQLITE_DONE)
            return rows
        }
        let before = try catalog()
        let reopened = try SQLiteStorage(configuration: configuration)
        try await reopened.open(schema: schema)
        try await reopened.migrate(to: schema)
        await reopened.close()
        let after = try catalog()
        #expect(after == before)
        if missingObjects {
            #expect(!after.contains { $0[1] == "_storagekit_blobs" })
            #expect(!after.contains { $0[1] == "_storagekit_audit_chrono" })
        }
    }
}
