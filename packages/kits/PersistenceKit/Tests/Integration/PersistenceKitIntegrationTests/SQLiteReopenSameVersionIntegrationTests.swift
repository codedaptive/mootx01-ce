import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import Testing

@Suite("SQLite reopen at the declared version", .persistenceScratchDirectory)
struct SQLiteReopenSameVersionIntegrationTests {
    @Test func reopenAtSameDeclaredVersionKeepsRowsAndLedgerWithoutRemigrate() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let configuration = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0))
        let originalTable = TableDeclaration(
            name: "records", columns: [.text("id"), .text("title"), .int("amount"), .blob("payload")],
            primaryKey: ["id"])
        let currentTable = TableDeclaration(
            name: "records",
            columns: [.text("id"), .text("title"), .int("amount"), .blob("payload"), .text("note", nullable: true)],
            primaryKey: ["id"])
        let markerTable = TableDeclaration(
            name: "migration_marker", columns: [.text("id"), .int("runs")], primaryKey: ["id"])
        let versionOne = SchemaDeclaration(kitID: "ReopenKit", version: 1, tables: [originalTable, markerTable])
        let versionTwo = SchemaDeclaration(
            kitID: "ReopenKit", version: 2, tables: [currentTable, markerTable],
            migrations: [
                Migration(fromVersion: 0, toVersion: 1, operations: []),
                Migration(fromVersion: 1, toVersion: 2, operations: [
                    .custom(sqlite: "UPDATE migration_marker SET runs = runs + 1 WHERE id = 'hop'", postgresql: nil),
                    .addColumn(table: "records", column: .text("note", nullable: true)),
                ]),
            ])

        do {
            let storage = try SQLiteStorage(configuration: configuration)
            try await storage.open(schema: versionOne)
            _ = try await storage.rowStore.insert(table: "migration_marker", values: ["id": .text("hop"), "runs": .int(0)])
            try await migrateSchema(of: storage, to: versionTwo, admission: mintSchemaUpgradeAdmission())
            _ = try await storage.rowStore.insert(table: "records", values: [
                "id": .text("a"), "title": .text("alpha"), "amount": .int(-17),
                "payload": .blob(Data([0x00, 0x80, 0xff])), "note": .text("first"),
            ])
            _ = try await storage.rowStore.insert(table: "records", values: [
                "id": .text("b"), "title": .text("beta"), "amount": .int(2048),
                "payload": .blob(Data([0xff, 0x00, 0x01, 0x7f])), "note": .text("second"),
            ])
            await storage.close()
        }

        let reopened = try SQLiteStorage(configuration: configuration)
        try await reopened.open(schema: versionTwo)
        #expect(try await reopened.schemaLedgerVersion(for: "ReopenKit") == .version(2))
        #expect(try await reopened.currentSchemaVersion(for: "ReopenKit") == 2)
        let rows = try await reopened.rowStore.query(table: "records", where: nil, orderBy: [], limit: nil, offset: nil)
        #expect(rows.count == 2)
        let a = try #require(rows.first { $0["id"] == .text("a") })
        #expect(a["title"] == .text("alpha"))
        #expect(a["amount"] == .int(-17))
        #expect(a["payload"] == .blob(Data([0x00, 0x80, 0xff])))
        #expect(a["note"] == .text("first"))
        let b = try #require(rows.first { $0["id"] == .text("b") })
        #expect(b["title"] == .text("beta"))
        #expect(b["amount"] == .int(2048))
        #expect(b["payload"] == .blob(Data([0xff, 0x00, 0x01, 0x7f])))
        #expect(b["note"] == .text("second"))
        let markers = try await reopened.rowStore.query(
            table: "migration_marker", where: nil, orderBy: [], limit: nil, offset: nil)
        #expect(markers.count == 1)
        #expect(markers.first?["runs"] == .int(1))
        await reopened.close()
    }
}
