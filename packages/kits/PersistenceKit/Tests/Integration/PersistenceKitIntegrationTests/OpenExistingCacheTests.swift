import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

private let legacyID = UUID()
private let madeText = "2026-03-04T05:06:07.000Z"

private let createLegacy = "CREATE TABLE legacy (id UUID PRIMARY KEY, made TIMESTAMPTZ)"
private let seedLegacy = "INSERT INTO legacy (id, made) VALUES ('\(legacyID.uuidString)', '\(madeText)')"

private func legacySchema(version: Int) -> SchemaDeclaration {
    SchemaDeclaration(
        kitID: "legacy", version: version,
        tables: [TableDeclaration(
            name: "legacy", columns: [.uuid("id"), .timestamp("made")], primaryKey: ["id"])])
}

private let cacheConfig = EstateCacheConfig(enabled: true, ceilingBytes: 1 << 20, sensitivityThreshold: 0)

struct OpenExistingCachePostgreSQLTests {

    private func writeLegacyEstate(_ url: String) async throws {
        let setup = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: url, poolSize: 2), cacheConfig: .disabled))
        try await setup.seedLegacy(version: 3, create: createLegacy, seed: seedLegacy)
        await setup.close()
    }

    private func warmStorage(_ url: String) async throws -> (PostgreSQLStorage, CachingRowStore) {
        try await writeLegacyEstate(url)
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: url, poolSize: 2), cacheConfig: cacheConfig))
        let cache = try #require(storage.rowStore as? CachingRowStore)
        let before = try await readLegacy(storage)
        #expect(before["made"] == nil, "an unregistered table decodes no column, so made is absent")
        try #require(await cache.isCached(table: "legacy", key: legacyID),
                     "the read must leave the row in the hot tier before openExisting")
        return (storage, cache)
    }

    private func readLegacy(_ storage: PostgreSQLStorage) async throws -> StorageRow {
        let rows = try await storage.rowStore.query(
            table: "legacy", where: .eq(Column(table: "legacy", name: "id"), .uuid(legacyID)),
            orderBy: [], limit: 1, offset: nil)
        return try #require(rows.first)
    }

    @Test(.freshPostgreSQLDatabase) func openExistingEvictsWarmRowOnSuccess() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let (storage, cache) = try await warmStorage(url)

        try await storage.openExisting(schema: legacySchema(version: 3))

        #expect(await cache.isCached(table: "legacy", key: legacyID) == false,
                "a successful openExisting must evict the present-read cache")
        let after = try await readLegacy(storage)
        let expected = try #require(ISO8601.date(from: madeText))
        #expect(after["made"] == .timestamp(expected),
                "after registration made reads as its declared timestamp (the read returned \(String(describing: after["made"])))")
        #expect(after["id"] == .uuid(legacyID))
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func openExistingEvictsWarmRowOnFailure() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let (storage, cache) = try await warmStorage(url)

        await #expect(throws: StorageError.self,
                      "a declaration at version 4 against a ledger at version 3 must be refused") {
            try await storage.openExisting(schema: legacySchema(version: 4))
        }

        #expect(await cache.isCached(table: "legacy", key: legacyID) == false,
                "a refused openExisting must evict the present-read cache")
        await storage.close()
    }
}
