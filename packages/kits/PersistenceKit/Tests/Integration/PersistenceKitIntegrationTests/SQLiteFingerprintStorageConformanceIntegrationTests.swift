import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLite3
import SubstrateTypes
import Testing

@Suite(.persistenceScratchDirectory)
struct SQLiteFingerprintStorageConformanceIntegrationTests {
    @Test(arguments: ["stored-bytes", "raw-read", "short-blob"])
    func fingerprintStorageConformance(_ scenario: String) async throws {
        let fixture = try FingerprintStorageFixture()
        let url = PersistenceScratchDirectory.url("fingerprint-\(scenario).sqlite")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5), cacheConfig: .disabled))
        let schema = SchemaDeclaration(kitID: "FingerprintStorage", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.text("id"), .fingerprint("fp")], primaryKey: ["id"])
        ])
        try await storage.open(schema: schema)
        let value: TypedValue = scenario == "stored-bytes" ? .fingerprint(fixture.fingerprint)
            : .blob(scenario == "raw-read" ? fixture.bytes : Data([1, 2, 3]))
        _ = try await storage.rowStore.insert(table: "items", values: ["id": .text("one"), "fp": value])
        if scenario == "stored-bytes" {
            var db: OpaquePointer?
            try #require(try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil) == SQLITE_OK)
            defer { sqlite3_close(db) }
            var stmt: OpaquePointer?
            try #require(sqlite3_prepare_v2(db, "SELECT hex(fp) FROM items", -1, &stmt, nil) == SQLITE_OK)
            defer { sqlite3_finalize(stmt) }
            try #require(sqlite3_step(stmt) == SQLITE_ROW)
            let raw = try #require(sqlite3_column_text(stmt, 0))
            #expect(String(cString: raw).lowercased() == fixture.hex)
        }
        let rows = try await storage.rowStore.query(table: "items")
        let expected: TypedValue = scenario == "short-blob" ? value : .fingerprint(fixture.fingerprint)
        #expect(rows.first?["fp"] == expected)
        await storage.close()
    }
}
