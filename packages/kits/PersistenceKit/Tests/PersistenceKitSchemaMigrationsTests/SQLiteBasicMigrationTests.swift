import Foundation
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import PersistenceKitSQLiteTestSupport
import PersistenceKitTestSupport
import Testing

@Suite(.persistenceScratchDirectory)
struct SQLiteBasicMigrationTests: SQLiteBasicFixtures {
    @Test func schemaMigration() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("basic.sqlite"))
        try await storage.open(schema: makeSchema(version: 1))
        let v1 = try await storage.currentSchemaVersion()
        #expect(v1 == 1)

        let v2 = SchemaDeclaration(
            kitID: "TestKit",
            version: 2,
            tables: [
                TableDeclaration(
                    name: "drawers",
                    columns: [
                        .uuid("row_id"),
                        .bitmap("adjective"),
                        .bitmap("operational"),
                        .bitmap("provenance"),
                        .text("verbatim"),
                        .timestamp("captured_at"),
                        .text("notes", nullable: true)
                    ],
                    primaryKey: ["row_id"]
                )
            ],
            migrations: [
                Migration(
                    fromVersion: 1,
                    toVersion: 2,
                    operations: [
                        .addColumn(table: "drawers", column: .text("notes", nullable: true))
                    ]
                )
            ]
        )
        try await migrateSchema(of: storage, to: v2, admission: mintSchemaUpgradeAdmission())
        let v2Version = try await storage.currentSchemaVersion()
        #expect(v2Version == 2)
        await storage.close()
    }
    @Test func sameKitMigrationRefreshesTypedTableDeclaration() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("basic.sqlite"))
        let v1 = SchemaDeclaration(
            kitID: "TypedMigrationKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "typed_rows",
                    columns: [.uuid("id")],
                    primaryKey: ["id"]
                )
            ]
        )
        let payloadColumn = ColumnDeclaration.uuid("payload_id", nullable: true)
        let v2 = SchemaDeclaration(
            kitID: "TypedMigrationKit",
            version: 2,
            tables: [
                TableDeclaration(
                    name: "typed_rows",
                    columns: [.uuid("id"), payloadColumn],
                    primaryKey: ["id"]
                )
            ],
            migrations: [
                Migration(
                    fromVersion: 1,
                    toVersion: 2,
                    operations: [.addColumn(table: "typed_rows", column: payloadColumn)]
                )
            ]
        )

        try await storage.open(schema: v1)
        try await migrateSchema(of: storage, to: v2, admission: mintSchemaUpgradeAdmission())
        let rowID = UUID()
        let payloadID = UUID()
        _ = try await storage.rowStore.insert(
            table: "typed_rows",
            values: ["id": .uuid(rowID), "payload_id": .uuid(payloadID)]
        )
        let rows = try await storage.rowStore.query(table: "typed_rows", where: nil)
        #expect(rows.count == 1)
        #expect(rows[0]["payload_id"] == .uuid(payloadID))
        await storage.close()
    }
}
