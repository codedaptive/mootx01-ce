// ResidentAdmissionCapTests+FullFetchFaultRowStore.swift
//
// The row store that fails or empties the next full fetch, behind `FullFetchFaultStorage`
// (ResidentAdmissionCapTests+FullFetchFaultStorage.swift).

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

// MARK: - Full-fetch fault decorator

/// A `RowStore` that faults one full fetch of the `vectors` table.
///
/// The float-index build reads `vectors` three ways: a count, a one-row
/// sample (`limit: 1`), then the full fetch (`limit: nil`). Arming the fault
/// lets the count and sample succeed, so the build reserves its charge, and
/// makes the next unlimited `vectors` query throw or return no rows. The fault
/// fires once; later queries forward unchanged.
///
/// `@unchecked Sendable`: each test builds its own instance and drives it
/// serially through the VectorStore actor, so the armed mode is never touched
/// concurrently.
final class FullFetchFaultRowStore: RowStore, @unchecked Sendable {

    /// What the faulted full fetch does.
    enum Mode { case throwing, empty }

    /// The injected failure of a `.throwing` fault.
    struct InjectedFetchError: Error {}

    private let backing: any RowStore
    /// The armed fault, cleared when it fires.
    var armed: Mode?

    init(backing: any RowStore) {
        self.backing = backing
    }

    func query(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?
    ) async throws -> [StorageRow] {
        if table == "vectors", limit == nil, let mode = armed {
            armed = nil
            switch mode {
            case .throwing: throw InjectedFetchError()
            case .empty: return []
            }
        }
        return try await backing.query(
            table: table, where: predicate,
            orderBy: orderBy, limit: limit, offset: offset)
    }

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await backing.insert(table: table, values: values)
    }

    @discardableResult
    func upsert(
        table: String,
        values: [String: TypedValue],
        conflictColumns: [String]
    ) async throws -> RowHandle {
        try await backing.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }

    @discardableResult
    func update(
        table: String,
        values: [String: TypedValue],
        where predicate: StoragePredicate
    ) async throws -> Int {
        try await backing.update(table: table, values: values, where: predicate)
    }

    @discardableResult
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await backing.delete(table: table, where: predicate)
    }

    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await backing.count(table: table, where: predicate)
    }
}
