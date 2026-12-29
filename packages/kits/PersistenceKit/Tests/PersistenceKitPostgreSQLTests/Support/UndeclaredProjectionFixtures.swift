// UndeclaredProjectionFixtures.swift
//
// The schemas, rows, storage, cache config and hashing decorator of
// UndeclaredProjectionPostgreSQLTests (UndeclaredProjectionPostgreSQLTests.swift).

import Testing
import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import SubstrateTypes

extension UndeclaredProjectionPostgreSQLTests {
    /// Two declared columns, `id` and `label`.
    static let schema = SchemaDeclaration(
        kitID: "UndeclaredProjectionPostgreSQL",
        version: 1,
        tables: [
            TableDeclaration(name: "items", columns: [.text("id"), .text("label")], primaryKey: ["id"])
        ]
    )

    static let byID = [OrderClause(column: Column(table: "items", name: "id"))]

    /// The refusal every read that names `ghost` must throw.
    static let ghost = StorageError.undeclaredColumn(table: "items", column: "ghost")

    /// What the declared-only twin reads return, in `byID` order.
    static let twinRows: [[String: TypedValue]] = [
        ["id": .text("r1"), "label": .text("alpha")],
        ["id": .text("r2"), "label": .text("beta")],
    ]

    static let datasetSchema = DatasetSchema(columns: [
        ColumnDeclaration(name: "id", type: .text),
        ColumnDeclaration(name: "label", type: .text, nullable: true),
    ])

    static let datasetRows: [[String: TypedValue]] = [
        ["id": .text("r1"), "label": .text("alpha")],
        ["id": .text("r2"), "label": .text("beta")],
    ]

    /// The storage for one case, on the case's own database, with two rows in `items`.
    /// It closes on every path. It fails, rather than returns, when there is no
    /// database: a case the gate let through must not pass without running.
    func withItemsStorage(_ body: (PostgreSQLStorage) async throws -> Void) async throws {
        let cs = try #require(
            PostgreSQLTestDatabase.url,
            "no database for this case: POSTGRES_TEST_URL is unset under POSTGRES_TEST_REQUIRED=1, or the case lacks .freshPostgreSQLDatabase")
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: cs, poolSize: 1),
            cacheConfig: .disabled))
        do {
            try await storage.open(schema: Self.schema)
            _ = try await storage.rowStore.insert(table: "items", values: ["id": .text("r1"), "label": .text("alpha")])
            _ = try await storage.rowStore.insert(table: "items", values: ["id": .text("r2"), "label": .text("beta")])
            try await body(storage)
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
    }

    static let cacheConfig = EstateCacheConfig(enabled: true, ceilingBytes: 1 << 20, sensitivityThreshold: 0)


    /// A hash-on-write decorator over `backing`. No table is hashable, and reads
    /// never reach its callbacks.
    func hashing(_ backing: any RowStore) -> HashingRowStore {
        HashingRowStore(backing: backing, config: HashOnWriteConfig(
            hashableTables: [],
            hashProvider: { _, _, _ in ContentHash(bytes: [UInt8](repeating: 0, count: 32)) },
            parentChainProvider: { _, _ in nil }
        ))
    }
}
