import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
import PersistenceKitTestSupport

@Suite("SQLite rebuildTable", .persistenceScratchDirectory)
struct SQLiteRebuildTableTests {

    private static func notes(whenNullable: Bool) -> TableDeclaration {
        TableDeclaration(
            name: "notes",
            columns: [.text("id"), .text("body"), .timestamp("when", nullable: whenNullable)],
            primaryKey: ["id"])
    }

    private static let bodyIndex = IndexDeclaration(
        name: "idx_notes_body", table: "notes", columns: ["body"], unique: true)

    private static func storage() throws -> SQLiteStorage {
        let directory = try PersistenceScratchDirectory.directory("rebuild-table")
        let url = directory.appendingPathComponent("estate.sqlite")
        let configuration = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0))
        return try SQLiteStorage(configuration: configuration)
    }

    @Test("rows carry across, the new NOT NULL holds, the declared index is back, and a repeat is a no-op")
    func rebuildCarriesRowsAndConstraint() async throws {
        let storage = try Self.storage()
        let v1 = SchemaDeclaration(kitID: "RebuildKit", version: 1, tables: [Self.notes(whenNullable: true)], indices: [Self.bodyIndex])
        try await storage.open(schema: v1)
        for (id, body, when) in [("a", "first", "2024-01-01T00:00:00Z"), ("b", "second", "2024-06-01T00:00:00Z")] {
            _ = try await storage.rowStore.insert(table: "notes", values: [
                "id": .text(id), "body": .text(body), "when": .text(when),
            ])
        }
        _ = try await storage.rowStore.insert(table: "notes", values: ["id": .text("c"), "body": .text("third")])

        let v2 = SchemaDeclaration(
            kitID: "RebuildKit", version: 2, tables: [Self.notes(whenNullable: false)], indices: [Self.bodyIndex],
            migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [
                .custom(sqlite: "UPDATE \"notes\" SET \"when\" = '2000-01-01T00:00:00Z' WHERE \"when\" IS NULL",
                        postgresql: "UPDATE \"notes\" SET \"when\" = '2000-01-01T00:00:00Z' WHERE \"when\" IS NULL"),
                .rebuildTable(name: "notes"),
            ])])
        try await migrateSchema(of: storage, to: v2, admission: mintSchemaUpgradeAdmission())
        #expect(try await storage.currentSchemaVersion(for: "RebuildKit") == 2)

        let rows = try await storage.rowStore.query(table: "notes", where: nil, orderBy: [], limit: nil, offset: nil)
        #expect(rows.count == 3)
        #expect(rows.first { $0["id"] == .text("a") }?["body"] == .text("first"))
        #expect(rows.first { $0["id"] == .text("c") }?["when"] != nil)

        await #expect(throws: (any Error).self) {
            _ = try await storage.rowStore.insert(table: "notes", values: ["id": .text("d"), "body": .text("fourth")])
        }
        await #expect(throws: (any Error).self) {
            _ = try await storage.rowStore.insert(table: "notes", values: [
                "id": .text("e"), "body": .text("first"), "when": .text("2024-01-01T00:00:00Z"),
            ])
        }

        let v3 = SchemaDeclaration(
            kitID: "RebuildKit", version: 3, tables: [Self.notes(whenNullable: false)], indices: [Self.bodyIndex],
            migrations: [Migration(fromVersion: 2, toVersion: 3, operations: [.rebuildTable(name: "notes")])])
        try await migrateSchema(of: storage, to: v3, admission: mintSchemaUpgradeAdmission())
        #expect(try await storage.rowStore.count(table: "notes", where: nil) == 3)
        await storage.close()
    }
}
