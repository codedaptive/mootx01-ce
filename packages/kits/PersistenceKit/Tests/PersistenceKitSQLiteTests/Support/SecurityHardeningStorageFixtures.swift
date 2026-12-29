// SecurityHardeningStorageFixtures.swift
// SecurityHardeningTests setup: the scratch storage, the opened store, the items schema and the projected query.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

// MARK: - Shared helpers

func securityHardeningMakeSQLiteStorage() throws -> SQLiteStorage {
    return try SQLiteStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .sqlite(url: PersistenceScratchDirectory.url("test.sqlite"), busyTimeout: 5.0)
    ))
}

/// A scratch store opened with `simpleSchema()`.
func securityHardeningStorage() async throws -> SQLiteStorage {
    let s = try securityHardeningMakeSQLiteStorage()
    try await s.open(schema: simpleSchema())
    return s
}

func simpleSchema() -> SchemaDeclaration {
    SchemaDeclaration(
        kitID: "SecurityHardeningSQLiteTestKit",
        version: 1,
        tables: [
            TableDeclaration(
                name: "items",
                columns: [.uuid("id"), .text("label"), .bitmap("flags")],
                primaryKey: ["id"]
            )
        ]
    )
}

/// Convenience: projected query through `any RowStore` existential.
/// Uses the full-form overload that accepts the `columns:` projection list.
func queryProjected(
    _ rowStore: any RowStore,
    table: String,
    columns: [String]
) async throws -> [StorageRow] {
    try await rowStore.query(
        table: table,
        where: nil,
        orderBy: [],
        limit: nil,
        offset: nil,
        columns: columns
    )
}
