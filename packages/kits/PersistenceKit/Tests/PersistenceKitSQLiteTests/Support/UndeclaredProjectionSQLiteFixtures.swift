// UndeclaredProjectionSQLiteFixtures.swift
// UndeclaredProjectionSQLiteTests setup: the row-store schema, the ghost-column store and the decorators.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import SubstrateTypes
import Testing

extension UndeclaredProjectionSQLiteTests {

    /// Two declared columns, `id` and `label`.
    static let schema = SchemaDeclaration(
        kitID: "UndeclaredProjectionSQLite",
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

    func openStorage(_ url: URL) throws -> SQLiteStorage {
        try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0)
        ))
    }

    /// An open store over `items` (rows r1 and r2) whose physical table also holds
    /// a `ghost` column with a value the declaration does not declare. The file is
    /// closed and reopened after the column is added, so the reader meets it on disk.
    func storeWithGhostColumn() async throws -> SQLiteStorage {
        let url = PersistenceScratchDirectory.url("undeclared-projection.sqlite")
        let first = try openStorage(url)
        try await first.open(schema: Self.schema)
        _ = try await first.rowStore.insert(table: "items", values: ["id": .text("r1"), "label": .text("alpha")])
        _ = try await first.rowStore.insert(table: "items", values: ["id": .text("r2"), "label": .text("beta")])
        await first.close()
        try execRawSQL(url, #"ALTER TABLE "items" ADD COLUMN "ghost" TEXT; UPDATE "items" SET "ghost" = 'planted';"#)
        let reopened = try openStorage(url)
        try await reopened.open(schema: Self.schema)
        return reopened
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
}
