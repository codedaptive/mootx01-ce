import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

@Suite("PostgreSQL schema evolution and the caching hot tier", .serialized)
struct MigrateCachePostgreSQLTests {

    private static let cacheConfig = EstateCacheConfig(
        enabled: true, ceilingBytes: 1 << 20, sensitivityThreshold: 0
    )

    private static let thingsWithoutLegacy: [TableDeclaration] = [
        TableDeclaration(
            name: "things",
            columns: [.uuid("id"), .text("name", nullable: true)],
            primaryKey: ["id"]
        )
    ]

    private static let v1 = SchemaDeclaration(
        kitID: "MigrateCachePostgreSQL",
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
        kitID: "MigrateCachePostgreSQL",
        version: 2,
        tables: thingsWithoutLegacy,
        migrations: [
            Migration(fromVersion: 1, toVersion: 2, operations: [
                .dropColumn(table: "things", columnName: "legacy"),
            ])
        ]
    )

    private static let v3Failing = SchemaDeclaration(
        kitID: "MigrateCachePostgreSQL",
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

    private func withLiveStorage(
        _ body: (PostgreSQLStorage) async throws -> Void
    ) async throws {
        guard let cs = PostgreSQLTestDatabase.url else { return }
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: cs, poolSize: 1),
            cacheConfig: Self.cacheConfig))
        do {
            try await storage.open(schema: Self.v1)
            try await body(storage)
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
    }

    private func row(_ storage: any Storage, _ id: UUID) async throws -> StorageRow? {
        let one: StoragePredicate = .eq(Column(table: "things", name: "id"), .uuid(id))
        return try await storage.rowStore.query(table: "things", where: one).first
    }

    private func seedAndWarm(_ storage: PostgreSQLStorage, _ id: UUID) async throws {
        _ = try await storage.rowStore.insert(table: "things", values: [
            "id": .uuid(id), "name": .text("a"), "legacy": .text("x"),
        ])
        try #require(await storage.waitForCacheInvalidations(1))
        let cache = try #require(storage.rowStore as? CachingRowStore)
        #expect(try await row(storage, id)?["legacy"] == .text("x"),
                "the warm-up read sees the seeded legacy column")
        try #require(await cache.isCached(table: "things", key: id),
                     "the warm-up read must leave the row in the hot tier before the evolution")
    }

    @Test(.freshPostgreSQLDatabase) func migrateDropColumnEvictsCachedRow() async throws {
        try await withLiveStorage { storage in
            let id = UUID()
            try await seedAndWarm(storage, id)

            try await migrateSchema(of: storage, to: Self.v2, admission: mintSchemaUpgradeAdmission())

            let after = try await row(storage, id)
            let shown = String(describing: after?["legacy"])
            #expect(after?["name"] == .text("a"), "the row survives the migration")
            #expect(after?["legacy"] == nil,
                    "the migration dropped legacy, so the next read must not return it (the read returned \(shown))")
        }
    }

    @Test(.freshPostgreSQLDatabase) func migrateFailureAfterCommittedHopEvictsCachedRow() async throws {
        try await withLiveStorage { storage in
            let id = UUID()
            try await seedAndWarm(storage, id)

            await #expect(throws: (any Error).self,
                          "the 2 to 3 hop adds a column to a table that does not exist, so migrate must throw") {
                try await migrateSchema(of: storage, to: Self.v3Failing, admission: mintSchemaUpgradeAdmission())
            }

            let after = try await row(storage, id)
            let shown = String(describing: after?["legacy"])
            #expect(after?["legacy"] == nil,
                    "the 1 to 2 hop committed before the failure, so the read must not return legacy (the read returned \(shown))")
        }
    }

    @Test(.freshPostgreSQLDatabase) func admittedMigrationEvictsCachedRow() async throws {
        try await withLiveStorage { storage in
            let id = UUID()
            try await seedAndWarm(storage, id)

            try await migrateSchema(of: storage, to: Self.v2, admission: mintSchemaUpgradeAdmission())

            let after = try await row(storage, id)
            let shown = String(describing: after?["legacy"])
            #expect(after?["name"] == .text("a"), "the row survives the open-time migration")
            #expect(after?["legacy"] == nil,
                    "the open-time migration dropped legacy, so the next read must not return it (the read returned \(shown))")
        }
    }
}
