import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

extension MigrateCacheTests {

    func makeCachingStorage(_ url: URL, schema: SchemaDeclaration) async throws -> SQLiteStorage {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5), cacheConfig: Self.cacheConfig
        ))
        try await storage.open(schema: schema)
        return storage
    }

    func writeUncachedEstate(_ url: URL, id: UUID) async throws {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5), cacheConfig: .disabled
        ))
        try await storage.open(schema: Self.v1)
        _ = try await storage.rowStore.insert(table: "things", values: [
            "id": .uuid(id), "name": .text("a"), "legacy": .text("x"),
        ])
        await storage.close()
    }

    func predicate(_ id: UUID) -> StoragePredicate {
        .eq(Column(table: "things", name: "id"), .uuid(id))
    }

    func row(_ storage: any Storage, _ id: UUID) async throws -> StorageRow? {
        try await storage.rowStore.query(
            table: "things", where: predicate(id), orderBy: [], limit: 1, offset: nil
        ).first
    }

    func warm(_ storage: SQLiteStorage, _ id: UUID) async throws {
        let cache = try #require(storage.rowStore as? CachingRowStore)
        #expect(try await row(storage, id)?["legacy"] == .text("x"),
                "the warm-up read sees the seeded legacy column")
        try #require(await cache.isCached(table: "things", key: id),
                     "the warm-up read must leave the row in the hot tier before the evolution")
    }
}
