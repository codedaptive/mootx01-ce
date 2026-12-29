import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

extension SQLiteKitIDValidationTests {

    func makeStorage(_ url: URL) throws -> SQLiteStorage {
        try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0)))
    }

    func populate(_ storage: any Storage) async throws {
        try await storage.open(schema: Self.baseLayout("OldKit"))
        _ = try await storage.rowStore.insert(table: "drawers", values: [
            "id": .uuid(UUID()), "name": .text("base drawer"),
        ])
        try await storage.open(schema: SchemaDeclaration(kitID: "Bystander", version: 7, tables: []))
        try await storage.open(schema: SchemaDeclaration(kitID: "NewKit", version: 2, tables: []))
    }

    func physicalColumns(_ url: URL) throws -> String {
        var db: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil)
        defer { sqlite3_close(db) }
        guard rc == SQLITE_OK, let db else {
            throw StorageError.backendError(underlying: "raw read-only open failed: \(rc)")
        }
        var statement: OpaquePointer?
        guard sqlite3_prepare_v2(db, "PRAGMA table_info(\"drawers\")", -1, &statement, nil) == SQLITE_OK else {
            throw StorageError.backendError(underlying: String(cString: sqlite3_errmsg(db)))
        }
        defer { sqlite3_finalize(statement) }
        var names: [String] = []
        while sqlite3_step(statement) == SQLITE_ROW {
            if let name = sqlite3_column_text(statement, 1) {
                names.append(String(cString: name))
            }
        }
        return names.sorted().joined(separator: ",")
    }
}
