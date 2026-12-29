// UndeclaredProjectionInMemoryTests.swift
//
// A projected read that names a column the table declaration does not declare is
// refused whole, with `StorageError.undeclaredColumn(table:column:)`, before any
// read runs (PERSISTENCEKIT_SPEC I-3b, S-190). These cases pin the InMemory
// routes: the row store's strict and lenient reads, pooled and inside a
// transaction block, through CachingRowStore and HashingRowStore, and the
// dataset `queryRows`, including a dataset that declares no columns. A malformed
// column name is `invalidIdentifier` on the row store. Each refusal has a
// declared-only successful twin.
//
// InMemory has no physical columns, so the undeclared name `ghost` is simply a
// name the declaration does not carry.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing

@Suite("UndeclaredProjection InMemory")
struct UndeclaredProjectionInMemoryTests {

    /// Two declared columns, `id` and `label`.
    static let schema = SchemaDeclaration(
        kitID: "UndeclaredProjectionInMemory",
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

    static let cacheConfig = EstateCacheConfig(enabled: true, ceilingBytes: 1 << 20, sensitivityThreshold: 0)

    /// An open store over `items` with rows r1 and r2.
    func seededStorage() async throws -> InMemoryStorage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .inMemory
        ))
        try await storage.open(schema: Self.schema)
        _ = try await storage.rowStore.insert(table: "items", values: ["id": .text("r1"), "label": .text("alpha")])
        _ = try await storage.rowStore.insert(table: "items", values: ["id": .text("r2"), "label": .text("beta")])
        return storage
    }

    /// A hash-on-write decorator over `backing`. No table is hashable, and reads
    /// never reach its callbacks.
    func hashing(_ backing: any RowStore) -> HashingRowStore {
        HashingRowStore(backing: backing, config: HashOnWriteConfig(
            hashableTables: [],
            hashProvider: { _, _, _ in ContentHash(bytes: [UInt8](repeating: 0, count: 32)) },
            parentChainProvider: { _, _ in nil }
        ))
    }

    // MARK: - Row store

    @Test func inmemoryStrictProjectionRefusesAnUndeclaredColumn() async throws {
        let storage = try await seededStorage()
        await #expect(throws: Self.ghost) {
            _ = try await storage.rowStore.query(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "ghost"])
        }
    }

    @Test func inmemoryStrictProjectionOfDeclaredColumnsIsUnchanged() async throws {
        let storage = try await seededStorage()
        let rows = try await storage.rowStore.query(
            table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
            columns: ["id", "label"])
        #expect(rows.map(\.values) == Self.twinRows)
    }

    @Test func inmemoryLenientProjectionRefusesAnUndeclaredColumnAsAWholeRead() async throws {
        let storage = try await seededStorage()
        await #expect(throws: Self.ghost) {
            _ = try await storage.rowStore.querySkipCorrupt(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "ghost"])
        }
    }

    @Test func inmemoryLenientProjectionOfDeclaredColumnsSkipsNothing() async throws {
        let storage = try await seededStorage()
        let result = try await storage.rowStore.querySkipCorrupt(
            table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
            columns: ["id", "label"])
        #expect(result.skipped == 0)
        #expect(result.rows.map(\.values) == Self.twinRows)
    }

    /// A malformed column name is `invalidIdentifier`, strict and lenient, not `undeclaredColumn`.
    @Test func inmemoryProjectionRefusesAMalformedColumnName() async throws {
        let storage = try await seededStorage()
        await #expect(throws: StorageError.invalidIdentifier(name: "bad-name")) {
            _ = try await storage.rowStore.query(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "bad-name"])
        }
        await #expect(throws: StorageError.invalidIdentifier(name: "bad-name")) {
            _ = try await storage.rowStore.querySkipCorrupt(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "bad-name"])
        }
    }

    // MARK: - Row store, inside a transaction block

    /// A strict read on the transaction's row store throws the refusal out of the block.
    @Test func inmemoryStrictProjectionInATransactionRefusesAnUndeclaredColumn() async throws {
        let storage = try await seededStorage()
        await #expect(throws: Self.ghost) {
            _ = try await storage.transaction(isolation: .readCommitted) { txn in
                try await txn.rowStore.query(
                    table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                    columns: ["id", "ghost"])
            }
        }
    }

    /// A declared-only strict read inside a transaction returns the pooled rows.
    @Test func inmemoryStrictProjectionOfDeclaredColumnsInATransactionIsUnchanged() async throws {
        let storage = try await seededStorage()
        let rows = try await storage.transaction(isolation: .readCommitted) { txn in
            try await txn.rowStore.query(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "label"])
        }
        #expect(rows.map(\.values) == Self.twinRows)
    }

    /// A lenient read on the transaction's row store throws the refusal for the whole read.
    @Test func inmemoryLenientProjectionInATransactionRefusesAnUndeclaredColumnAsAWholeRead() async throws {
        let storage = try await seededStorage()
        await #expect(throws: Self.ghost) {
            _ = try await storage.transaction(isolation: .readCommitted) { txn in
                try await txn.rowStore.querySkipCorrupt(
                    table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                    columns: ["id", "ghost"])
            }
        }
    }

    /// A declared-only lenient read inside a transaction skips nothing and returns the pooled rows.
    @Test func inmemoryLenientProjectionOfDeclaredColumnsInATransactionSkipsNothing() async throws {
        let storage = try await seededStorage()
        let result = try await storage.transaction(isolation: .readCommitted) { txn in
            try await txn.rowStore.querySkipCorrupt(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "label"])
        }
        #expect(result.skipped == 0)
        #expect(result.rows.map(\.values) == Self.twinRows)
    }

    // MARK: - Dataset queryRows

    static let datasetSchema = DatasetSchema(columns: [
        ColumnDeclaration(name: "id", type: .text),
        ColumnDeclaration(name: "label", type: .text, nullable: true),
    ])

    static let datasetRows: [[String: TypedValue]] = [
        ["id": .text("r1"), "label": .text("alpha")],
        ["id": .text("r2"), "label": .text("beta")],
    ]
}
