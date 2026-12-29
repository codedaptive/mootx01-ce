// SensitivityOutboundTests+HeldRows.swift
//
// A row store for SensitivityOutboundTests that holds fixed rows for one table.

import Foundation
import os
import Testing
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
@testable import LocusKit

extension SensitivityOutboundTests {
    /// A row store that holds fixed rows for one table, including ids a real store
    /// will not write and batches for retraction. Writes are refused.
    struct HeldRows: RowStore {
        let table: String
        let rows: [StorageRow]

        private static let refused = StorageError.featureGated(feature: "HeldRows writes")
        private func held(in table: String) -> [StorageRow] { table == self.table ? rows : [] }

        func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle { throw Self.refused }
        func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            throw Self.refused
        }
        func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
            throw Self.refused
        }
        func delete(table: String, where predicate: StoragePredicate) async throws -> Int { throw Self.refused }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?) async throws -> [StorageRow] { held(in: table) }
        func count(table: String, where predicate: StoragePredicate?) async throws -> Int { held(in: table).count }
    }
}
