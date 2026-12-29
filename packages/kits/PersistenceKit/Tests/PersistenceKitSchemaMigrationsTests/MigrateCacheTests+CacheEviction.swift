import PersistenceKitSchemaMigrations
import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

extension MigrateCacheTests {

    @Test("migrate that drops a column evicts the warm cached row")
    func migrateDropColumnEvictsCachedRow() async throws {
        let dir = try PersistenceScratchDirectory.directory("migrate-drop-column-cache")
        let url = dir.appendingPathComponent("estate.sqlite")
        let id = UUID()
        try await writeUncachedEstate(url, id: id)
        let estate = try await makeCachingStorage(url, schema: Self.v1)
        try await warm(estate, id)

        try await migrateSchema(of: estate, to: Self.v2, admission: mintSchemaUpgradeAdmission())

        let after = try await row(estate, id)
        #expect(Set(try #require(after).values.keys) == Set(["id", "name"]),
                "the row must have exactly the surviving table columns")
        let shown = String(describing: after?["legacy"])
        #expect(after?["name"] == .text("a"), "the row survives the migration")
        #expect(after?["legacy"] == nil,
                "the migration dropped legacy, so the next read must not return it (the read returned \(shown))")
        await estate.close()
    }

    @Test("migrate that throws after a committed hop evicts the warm cached row")
    func migrateFailureAfterCommittedHopEvictsCachedRow() async throws {
        let dir = try PersistenceScratchDirectory.directory("migrate-failure-cache")
        let url = dir.appendingPathComponent("estate.sqlite")
        let id = UUID()
        try await writeUncachedEstate(url, id: id)
        let estate = try await makeCachingStorage(url, schema: Self.v1)
        try await warm(estate, id)

        await #expect(throws: (any Error).self,
                      "the 2 to 3 hop adds a column to a table that does not exist, so migrate must throw") {
            try await migrateSchema(of: estate, to: Self.v3Failing, admission: mintSchemaUpgradeAdmission())
        }

        let after = try await row(estate, id)
        #expect(Set(try #require(after).values.keys) == Set(["id", "name"]),
                "the row must have exactly the surviving table columns")
        let shown = String(describing: after?["legacy"])
        #expect(after?["legacy"] == nil,
                "the 1 to 2 hop committed before the failure, so the read must not return legacy (the read returned \(shown))")
        await estate.close()
    }

    @Test("open at a higher version evicts the warm cached row")
    func admittedMigrationEvictsCachedRow() async throws {
        let dir = try PersistenceScratchDirectory.directory("open-schema-migration-cache")
        let url = dir.appendingPathComponent("estate.sqlite")
        let id = UUID()
        try await writeUncachedEstate(url, id: id)
        let estate = try await makeCachingStorage(url, schema: Self.v1)
        try await warm(estate, id)

        try await migrateSchema(of: estate, to: Self.v2, admission: mintSchemaUpgradeAdmission())

        let after = try await row(estate, id)
        #expect(Set(try #require(after).values.keys) == Set(["id", "name"]),
                "the row must have exactly the surviving table columns")
        let shown = String(describing: after?["legacy"])
        #expect(after?["name"] == .text("a"), "the row survives the open-time migration")
        #expect(after?["legacy"] == nil,
                "the open-time migration dropped legacy, so the next read must not return it (the read returned \(shown))")
        await estate.close()
    }

}
