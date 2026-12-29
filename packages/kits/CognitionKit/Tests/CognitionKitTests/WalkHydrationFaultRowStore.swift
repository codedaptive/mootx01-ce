// WalkHydrationFaultRowStore.swift
//
// The row-store decorator through which WalkHydrationFaultingStorage's queries
// meet the WalkHydrationFault.

import Foundation
import PersistenceKit

/// A forwarding `RowStore` whose queries go through a `WalkHydrationFault`.
/// Every write forwards unchanged.
final class WalkHydrationFaultRowStore: RowStore, @unchecked Sendable {
    private let inner: any RowStore
    private let fault: WalkHydrationFault

    init(wrapping inner: any RowStore, fault: WalkHydrationFault) {
        self.inner = inner
        self.fault = fault
    }

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await inner.insert(table: table, values: values)
    }

    func upsert(
        table: String, values: [String: TypedValue], conflictColumns: [String]
    ) async throws -> RowHandle {
        try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }

    @discardableResult
    func update(
        table: String, values: [String: TypedValue], where predicate: StoragePredicate
    ) async throws -> Int {
        try await inner.update(table: table, values: values, where: predicate)
    }

    @discardableResult
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await inner.delete(table: table, where: predicate)
    }

    func query(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
        limit: Int?, offset: Int?
    ) async throws -> [StorageRow] {
        if let err = fault.tick(table: table) { throw err }
        return try await inner.query(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }

    func query(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
        limit: Int?, offset: Int?, columns: [String]?
    ) async throws -> [StorageRow] {
        if let err = fault.tick(table: table) { throw err }
        return try await inner.query(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset,
            columns: columns)
    }

    func querySkipCorrupt(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
        limit: Int?, offset: Int?, columns: [String]?
    ) async throws -> (rows: [StorageRow], skipped: Int) {
        if let err = fault.tick(table: table) { throw err }
        return try await inner.querySkipCorrupt(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset,
            columns: columns)
    }

    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await inner.count(table: table, where: predicate)
    }

    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await inner.insertSync(table: table, values: values)
    }

    func upsertSync(
        table: String, values: [String: TypedValue], conflictColumns: [String]
    ) async throws -> RowHandle {
        try await inner.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
    }

    @discardableResult
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await inner.deleteSync(table: table, where: predicate)
    }
}
