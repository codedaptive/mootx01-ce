// ConformanceRunner+RowKeyStorage.swift

import Testing
import Foundation
import PersistenceKit
import SubstrateTypes

extension ConformanceRunner {
    /// Opens a storage with one keyless table `table` (TEXT `row_id`, `name` and `v`) and a
    /// unique index on `name`, which is the conflict target of the upsert fixtures. `row_id`
    /// and `v` are nullable: an upsert names only the columns it writes, so its insert half can
    /// leave either unset, and a NOT NULL column fails that half before the conflict check runs.
    /// The caller closes the returned storage.
    func openNameKeyedStorage(table: String) async throws -> any Storage {
        try await openRowKeyStorage(
            declared: [TableDeclaration(
                name: table,
                columns: [.text("row_id", nullable: true), .text("name"), .text("v", nullable: true)],
                primaryKey: [])],
            indices: [IndexDeclaration(name: "\(table)_name", table: table, columns: ["name"], unique: true)],
            undeclaredCreates: [])
    }

    /// Runs `body` against the row store `path` names and returns its result. The transaction
    /// path commits when `body` returns and rolls back when it throws.
    func withRowStore<T: Sendable>(
        _ storage: any Storage,
        _ path: RowKeyFixturePath,
        _ body: @escaping @Sendable (any RowStore) async throws -> T
    ) async throws -> T {
        switch path {
        case .pooled:
            return try await body(storage.rowStore)
        case .transaction:
            return try await storage.transaction { tx in try await body(tx.rowStore) }
        }
    }

    /// Opens a fresh storage on `declared` at version 1 with `indices`. When `undeclaredCreates`
    /// holds statements, it migrates to version 2 and runs them. The version 2 table list omits
    /// the tables those statements create, so each one sits outside the opened schema. The
    /// caller closes the returned storage.
    func openRowKeyStorage(
        declared: [TableDeclaration],
        indices: [IndexDeclaration] = [],
        undeclaredCreates: [String]
    ) async throws -> any Storage {
        let storage = try await factory()
        do {
            try await storage.open(schema: SchemaDeclaration(
                kitID: "ConformanceRowKeyKit", version: 1, tables: declared, indices: indices))
            if !undeclaredCreates.isEmpty {
                try await migrate(storage, SchemaDeclaration(
                    kitID: "ConformanceRowKeyKit", version: 2, tables: declared, indices: indices,
                    migrations: [Migration(fromVersion: 1, toVersion: 2, operations: undeclaredCreates.map {
                        SchemaOperation.custom(sqlite: $0, postgresql: $0)
                    })]))
            }
        } catch {
            await storage.close()
            throw error
        }
        return storage
    }
}
