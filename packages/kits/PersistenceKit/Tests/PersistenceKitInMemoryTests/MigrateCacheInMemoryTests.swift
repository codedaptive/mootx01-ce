import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitInMemory

@Suite("InMemory schema evolution and the caching hot tier")
struct MigrateCacheInMemoryTests {

    private static let cacheConfig = EstateCacheConfig(
        enabled: true, ceilingBytes: 1_000_000, sensitivityThreshold: 2
    )

    private static let thingsWithoutLegacy: [TableDeclaration] = [
        TableDeclaration(
            name: "things",
            columns: [.uuid("id"), .text("name", nullable: true)],
            primaryKey: ["id"]
        )
    ]

    private static let v1 = SchemaDeclaration(
        kitID: "MigrateCacheInMemory",
        version: 1,
        tables: [
            TableDeclaration(
                name: "things",
                columns: [.uuid("id"), .text("name", nullable: true), .text("legacy", nullable: true)],
                primaryKey: ["id"]
            )
        ]
    )

    private static let v2 = SchemaDeclaration(
        kitID: "MigrateCacheInMemory",
        version: 2,
        tables: thingsWithoutLegacy,
        migrations: [
            Migration(fromVersion: 1, toVersion: 2, operations: [
                .dropColumn(table: "things", columnName: "legacy"),
            ])
        ]
    )

    private static let v3Failing = SchemaDeclaration(
        kitID: "MigrateCacheInMemory",
        version: 3,
        tables: thingsWithoutLegacy,
        migrations: [
            Migration(fromVersion: 1, toVersion: 2, operations: [
                .dropColumn(table: "things", columnName: "legacy"),
            ]),
            Migration(fromVersion: 2, toVersion: 3, operations: [
                .addColumn(table: "no_such_table", column: .text("extra", nullable: true)),
            ]),
        ]
    )

    private func predicate(_ id: UUID) -> StoragePredicate {
        .eq(Column(table: "things", name: "id"), .uuid(id))
    }

    private func row(_ storage: any Storage, _ id: UUID) async throws -> StorageRow? {
        try await storage.rowStore.query(
            table: "things", where: predicate(id), orderBy: [], limit: 1, offset: nil
        ).first
    }

    private func makeWarmEstate(id: UUID) async throws -> InMemoryStorage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory, cacheConfig: Self.cacheConfig
        ))
        try await storage.open(schema: Self.v1)
        let invalidator = try #require(storage.cacheInvalidator)
        invalidator.cancel()
        try #require(invalidator.isCancelled, "the invalidator must be cancelled before the seed write")
        _ = try await storage.rowStore.insert(table: "things", values: [
            "id": .uuid(id), "name": .text("a"), "legacy": .text("x"),
        ])
        let cache = try #require(storage.rowStore as? CachingRowStore)
        #expect(try await row(storage, id)?["legacy"] == .text("x"),
                "the warm-up read sees the seeded legacy column")
        try #require(await cache.isCached(table: "things", key: id),
                     "the warm-up read must leave the row in the hot tier before the evolution")
        return storage
    }

    @Test("migrate that drops a column evicts the warm cached row")
    func migrateDropColumnEvictsCachedRow() async throws {
        let id = UUID()
        let estate = try await makeWarmEstate(id: id)

        try await estate.runAdmittedLadder(Self.v2)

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
        let id = UUID()
        let estate = try await makeWarmEstate(id: id)

        await #expect(throws: (any Error).self,
                      "the 2 to 3 hop adds a column to a table that does not exist, so migrate must throw") {
            try await estate.runAdmittedLadder(Self.v3Failing)
        }

        let after = try await row(estate, id)
        #expect(Set(try #require(after).values.keys) == Set(["id", "name"]),
                "the row must have exactly the surviving table columns")
        let shown = String(describing: after?["legacy"])
        #expect(after?["legacy"] == nil,
                "the 1 to 2 hop persisted before the failure, so the read must not return legacy (the read returned \(shown))")
        await estate.close()
    }

    @Test(arguments: [false, true])
    func refusedHopEvictsCacheAndKeepsLegacyColumn(migrate: Bool) async throws {
        let id = UUID()
        let estate = try await makeWarmEstate(id: id)
        let cache = try #require(estate.rowStore as? CachingRowStore)
        await #expect(throws: StorageError.frozenSchemaRequiresMigration(kitID: "MigrateCacheInMemory", storedVersion: 1, declaredVersion: 2)) {
            if migrate { try await estate.migrate(to: Self.v2) }
            else { try await estate.open(schema: Self.v2) }
        }
        #expect(await cache.isCached(table: "things", key: id) == false)
        #expect(try await row(estate, id)?["legacy"] == .text("x"))
        #expect(try await estate.currentSchemaVersion(for: "MigrateCacheInMemory") == 1)
        await estate.close()
    }
}
