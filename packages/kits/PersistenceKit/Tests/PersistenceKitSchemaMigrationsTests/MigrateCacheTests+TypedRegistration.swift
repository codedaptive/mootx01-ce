import PersistenceKitSchemaMigrations
import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

extension MigrateCacheTests {
    @Test("migrate after ADD COLUMN refreshes the typed table declaration")
    func migrateAddColumnRefreshesTypedTableDeclaration() async throws {
        let dir = try PersistenceScratchDirectory.directory("migrate-add-column-typed-declaration")
        let estate = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite"), busyTimeout: 5),
            cacheConfig: .disabled
        ))
        let payloadColumn = ColumnDeclaration.uuid("payload_id", nullable: true)
        let v1 = SchemaDeclaration(
            kitID: "TypedMigrationKit",
            version: 1,
            tables: ["typed_rows", "drawers", "nodes"].map {
                TableDeclaration(name: $0, columns: [.uuid("id")], primaryKey: ["id"])
            }
        )
        let v2 = SchemaDeclaration(
            kitID: "TypedMigrationKit",
            version: 2,
            tables: [
                TableDeclaration(name: "typed_rows", columns: [.uuid("id"), payloadColumn], primaryKey: ["id"]),
                TableDeclaration(name: "drawers", columns: [.uuid("id"), payloadColumn], primaryKey: ["id"]),
                TableDeclaration(name: "nodes", columns: [.uuid("id")], primaryKey: ["id"]),
            ],
            migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [
                .addColumn(table: "typed_rows", column: payloadColumn),
                .addColumn(table: "drawers", column: payloadColumn),
            ])]
        )

        try await estate.open(schema: v1)
        try await migrateSchema(of: estate, to: v2, admission: mintSchemaUpgradeAdmission())
        let rowID = UUID()
        let payloadID = UUID()
        _ = try await estate.rowStore.insert(
            table: "typed_rows",
            values: ["id": .uuid(rowID), "payload_id": .uuid(payloadID)]
        )
        _ = try await estate.rowStore.insert(
            table: "drawers",
            values: ["id": .uuid(rowID), "payload_id": .uuid(payloadID)]
        )

        let rows = try await estate.rowStore.query(table: "typed_rows", where: nil)
        #expect(rows.count == 1)
        #expect(rows[0]["payload_id"] == .uuid(payloadID),
                "the committed ADD COLUMN must decode payload_id as a uuid on typed reads")

        let snapshot = try await estate.captureInventorySnapshot()
        let drawer = try #require(snapshot.drawers.first)
        #expect(Set(drawer.values.keys) == Set(["id", "payload_id"]),
                "the inventory snapshot must include the committed payload_id column")
        #expect(drawer["payload_id"] == .uuid(payloadID),
                "the inventory snapshot must decode payload_id as a uuid")
        await estate.close()
    }
}
