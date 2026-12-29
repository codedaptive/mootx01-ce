// FaultingRowStore.swift

import Foundation
import PersistenceKit

// MARK: - FaultingRowStore

/// A forwarding `RowStore` that injects a fault into `query` for the
/// target table while armed.
///
/// All other calls — `insert`, `upsert`, `update`, `delete`, `count` —
/// are forwarded to the wrapped row store, after passing the optional
/// `WriteHold` for writes.
final class FaultingRowStore: RowStore, @unchecked Sendable {

    private let inner: any RowStore
    private let cell: FaultCell
    private let hold: WriteHold?

    init(wrapping inner: any RowStore, cell: FaultCell, hold: WriteHold?) {
        self.inner = inner
        self.cell = cell
        self.hold = hold
    }

    // MARK: Required RowStore methods

    func insert(
        table: String,
        values: [String: TypedValue]
    ) async throws -> RowHandle {
        try await hold?.pass(table: table)
        return try await inner.insert(table: table, values: values)
    }

    func upsert(
        table: String,
        values: [String: TypedValue],
        conflictColumns: [String]
    ) async throws -> RowHandle {
        try await hold?.pass(table: table)
        return try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }

    @discardableResult
    func update(
        table: String,
        values: [String: TypedValue],
        where predicate: StoragePredicate
    ) async throws -> Int {
        try await hold?.pass(table: table)
        return try await inner.update(table: table, values: values, where: predicate)
    }

    @discardableResult
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await hold?.pass(table: table)
        return try await inner.delete(table: table, where: predicate)
    }

    func query(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?
    ) async throws -> [StorageRow] {
        // Fire fault for the armed table; forward everything else.
        if let err = cell.tryFire(table: table) { throw err }
        return try await inner.query(
            table: table,
            where: predicate,
            orderBy: orderBy,
            limit: limit,
            offset: offset
        )
    }

    func query(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        columns: [String]?
    ) async throws -> [StorageRow] {
        // Fire fault before any projection; forward otherwise.
        if let err = cell.tryFire(table: table) { throw err }
        return try await inner.query(
            table: table,
            where: predicate,
            orderBy: orderBy,
            limit: limit,
            offset: offset,
            columns: columns
        )
    }

    func querySkipCorrupt(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        columns: [String]?
    ) async throws -> (rows: [StorageRow], skipped: Int) {
        // Fire fault before any query; forward otherwise.
        if let err = cell.tryFire(table: table) { throw err }
        return try await inner.querySkipCorrupt(
            table: table,
            where: predicate,
            orderBy: orderBy,
            limit: limit,
            offset: offset,
            columns: columns
        )
    }

    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await inner.count(table: table, where: predicate)
    }

    func countGrouped(table: String, groupBy: GroupKey, where predicate: StoragePredicate?) async throws -> [RowGroupCount] {
        try await inner.countGrouped(table: table, groupBy: groupBy, where: predicate)
    }

    // Sync-tagged write paths: forward to inner (faults are query-side only).

    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await inner.insertSync(table: table, values: values)
    }

    func upsertSync(
        table: String,
        values: [String: TypedValue],
        conflictColumns: [String]
    ) async throws -> RowHandle {
        try await inner.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
    }

    @discardableResult
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await inner.deleteSync(table: table, where: predicate)
    }
}
