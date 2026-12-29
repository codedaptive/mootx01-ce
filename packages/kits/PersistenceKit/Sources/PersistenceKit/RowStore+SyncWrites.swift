// RowStore+SyncWrites.swift
//
// Protocol defaults of the RowStore sync-tagged writes.

import Foundation
import SubstrateTypes

public extension RowStore {
    // MARK: - Sync-tagged write defaults (CVK-ICLOUD P1-M1)

    /// Default: delegates to `insert`. Conformers not in the sync path (e.g.
    /// PostgreSQLRowStore) inherit this safe passthrough; the origin is dropped
    /// because those conformers do not participate in ConvergenceKit's echo
    /// suppression chain.
    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await insert(table: table, values: values)
    }

    /// Default: delegates to `upsert`. See `insertSync` for rationale.
    func upsertSync(
        table: String,
        values: [String: TypedValue],
        conflictColumns: [String]
    ) async throws -> RowHandle {
        try await upsert(table: table, values: values, conflictColumns: conflictColumns)
    }

    /// Default: delegates to `delete`. See `insertSync` for rationale.
    @discardableResult
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await delete(table: table, where: predicate)
    }
}
