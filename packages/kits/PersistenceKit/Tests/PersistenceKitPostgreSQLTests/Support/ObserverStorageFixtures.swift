// ObserverStorageFixtures.swift
//
// The schemas, storages, inserts and predicates
// of PostgreSQLObserverTests (PostgreSQLObserverTests.swift).

@testable import PersistenceKitPostgreSQL
import Foundation
import PersistenceKit
import PersistenceKitPostgreSQLTestSupport
import Testing

extension PostgreSQLObserverTests {
    static let schema = SchemaDeclaration(
        kitID: "PostgreSQLObserverTests",
        version: 1,
        tables: [
            TableDeclaration(name: "items",
                columns: [.uuid("id"), .text("val", nullable: true)],
                primaryKey: ["id"]),
        ])

    static let datasetSchema = DatasetSchema(
        columns: [.uuid("row_id"), .text("v")], primaryKeyColumn: "row_id")

    /// The same cache shape the backend lifecycle tests use.
    static let cacheConfig = EstateCacheConfig(
        enabled: true, ceilingBytes: 1_000_000, sensitivityThreshold: 2)

    /// Rounds for the subscribe-first cases. Each round subscribes or writes afresh,
    /// so one run covers many interleavings; a missed change stops the run at once.
    static let subscribeFirstRounds = 50

    /// A storage that is never opened and never dials its URL.
    static func unusedStorage() -> PostgreSQLStorage {
        PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .postgresql(connectionString: pgObserverUnusedURL),
            cacheConfig: .disabled))
    }

    /// Runs `body` on a storage opened on the case's own database
    /// (`.freshPostgreSQLDatabase`) and closes it on every path. A missing trait fails
    /// the case through `#require`; it never returns silently.
    func withLiveStorage(
        cache: EstateCacheConfig = .disabled,
        _ body: (PostgreSQLStorage) async throws -> Void
    ) async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .postgresql(connectionString: url, poolSize: 2),
            cacheConfig: cache))
        do {
            try await storage.open(schema: Self.schema)
            try await body(storage)
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
    }

    /// Inserts one `items` row with key `key` and value `value` through `rows`.
    func insertItem(_ rows: any RowStore, _ key: UUID, _ value: String) async throws {
        _ = try await rows.insert(table: "items", values: ["id": .uuid(key), "val": .text(value)])
    }

    /// The predicate that selects the `items` rows whose `val` is `value`.
    func valIs(_ value: String) -> StoragePredicate {
        .eq(Column(table: "items", name: "val"), .text(value))
    }
}
