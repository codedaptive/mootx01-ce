import PersistenceKitSchemaMigrations
import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

@Suite("SQLite schema evolution and the caching hot tier", .persistenceScratchDirectory)
struct MigrateCacheTests {

    @Test("uncached reads after DROP COLUMN return exactly the new table shape")
    func uncachedReadAfterDropColumnReturnsNewShape() async throws {
        let dir = try PersistenceScratchDirectory.directory("migrate-drop-column-uncached-shape")
        let url = dir.appendingPathComponent("estate.sqlite")
        let id = UUID()
        try await writeUncachedEstate(url, id: id)
        let estate = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5), cacheConfig: .disabled
        ))
        try await estate.open(schema: Self.v1)
        let before = try #require(try await row(estate, id))
        #expect(Set(before.values.keys) == Set(["id", "name", "legacy"]))

        try await migrateSchema(of: estate, to: Self.v2, admission: mintSchemaUpgradeAdmission())

        let after = try #require(try await row(estate, id))
        #expect(Set(after.values.keys) == Set(["id", "name"]),
                "the uncached read must contain only the surviving table columns")
        #expect(after["id"] == .uuid(id))
        #expect(after["name"] == .text("a"))
        await estate.close()
    }

    @Test("projected reads after DROP COLUMN return exactly the requested columns")
    func projectedReadAfterDropColumnReturnsNewShape() async throws {
        let dir = try PersistenceScratchDirectory.directory("migrate-drop-column-projected-shape")
        let url = dir.appendingPathComponent("estate.sqlite")
        let id = UUID()
        try await writeUncachedEstate(url, id: id)
        let estate = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5), cacheConfig: .disabled
        ))
        try await estate.open(schema: Self.v1)
        let before = try await estate.rowStore.query(
            table: "things", where: predicate(id), orderBy: [], limit: 1, offset: nil,
            columns: ["id", "name"]
        )
        #expect(Set(try #require(before.first).values.keys) == Set(["id", "name"]))

        try await migrateSchema(of: estate, to: Self.v2, admission: mintSchemaUpgradeAdmission())

        let after = try await estate.rowStore.query(
            table: "things", where: predicate(id), orderBy: [], limit: 1, offset: nil,
            columns: ["id", "name"]
        )
        #expect(Set(try #require(after.first).values.keys) == Set(["id", "name"]))
        #expect(after.first?["name"] == .text("a"))
        await estate.close()
    }

    @Test("skip-corrupt reads after DROP COLUMN return exactly the new table shape",
          arguments: [nil, [], ["id", "name"]] as [[String]?])
    func skipCorruptReadAfterDropColumnReturnsNewShape(columns: [String]?) async throws {
        let dir = try PersistenceScratchDirectory.directory("migrate-drop-column-skip-corrupt-shape")
        let url = dir.appendingPathComponent("estate.sqlite")
        let id = UUID()
        try await writeUncachedEstate(url, id: id)
        let estate = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5), cacheConfig: .disabled
        ))
        try await estate.open(schema: Self.v1)
        let before = try await estate.rowStore.querySkipCorrupt(
            table: "things", where: predicate(id), orderBy: [], limit: 1, offset: nil,
            columns: columns
        )
        let expectedBefore = columns?.isEmpty == false ? ["id", "name"] : ["id", "name", "legacy"]
        #expect(Set(try #require(before.rows.first).values.keys) == Set(expectedBefore))
        #expect(before.skipped == 0)

        try await migrateSchema(of: estate, to: Self.v2, admission: mintSchemaUpgradeAdmission())

        let after = try await estate.rowStore.querySkipCorrupt(
            table: "things", where: predicate(id), orderBy: [], limit: 1, offset: nil,
            columns: columns
        )
        #expect(Set(try #require(after.rows.first).values.keys) == Set(["id", "name"]))
        #expect(after.rows.first?["name"] == .text("a"))
        #expect(after.skipped == 0)
        await estate.close()
    }

    @Test("inventory snapshots after DROP COLUMN return exactly the new table shape")
    func inventorySnapshotAfterDropColumnReturnsNewShape() async throws {
        let dir = try PersistenceScratchDirectory.directory("migrate-drop-column-inventory-shape")
        let estate = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite"), busyTimeout: 5),
            cacheConfig: .disabled
        ))
        let initial = Self.inventoryV1
        let migrated = Self.inventoryV2
        try await estate.open(schema: initial)
        for table in ["drawers", "nodes"] {
            _ = try await estate.rowStore.insert(table: table, values: [
                "id": .uuid(UUID()), "name": .text(table), "legacy": .text("x"),
            ])
        }
        let before = try await estate.captureInventorySnapshot()
        #expect(Set(try #require(before.drawers.first).values.keys) == Set(["id", "name", "legacy"]))
        #expect(Set(try #require(before.nodes.first).values.keys) == Set(["id", "name", "legacy"]))

        try await migrateSchema(of: estate, to: migrated, admission: mintSchemaUpgradeAdmission())

        let after = try await estate.captureInventorySnapshot()
        #expect(Set(try #require(after.drawers.first).values.keys) == Set(["id", "name"]))
        #expect(Set(try #require(after.nodes.first).values.keys) == Set(["id", "name"]))
        await estate.close()
    }
}
