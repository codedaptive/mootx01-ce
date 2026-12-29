// SynapseKitIntegrationTestSupport+TappedRows.swift
//
// Shadow mutation transaction: the row store that counts every call on its `RowTap` (RowTap.swift).

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
@testable import SynapseKit

/// A row store that forwards every requirement to `backing`, counted by the tap.
struct TappedRows: RowStore {
    let backing: any RowStore
    let tap: RowTap

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await tap.counted { try await backing.insert(table: table, values: values) }
    }

    @discardableResult
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await tap.counted {
            try await backing.upsert(table: table, values: values, conflictColumns: conflictColumns)
        }
    }

    @discardableResult
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        try await tap.counted { try await backing.update(table: table, values: values, where: predicate) }
    }

    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await tap.counted { try await backing.delete(table: table, where: predicate) }
    }

    func query(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?
    ) async throws -> [StorageRow] {
        try await tap.counted {
            try await backing.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        }
    }

    func query(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?,
        columns: [String]?
    ) async throws -> [StorageRow] {
        try await tap.counted {
            try await backing.query(
                table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
        }
    }

    func querySkipCorrupt(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?,
        columns: [String]?
    ) async throws -> (rows: [StorageRow], skipped: Int) {
        try await tap.counted {
            try await backing.querySkipCorrupt(
                table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
        }
    }

    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await tap.counted { try await backing.count(table: table, where: predicate) }
    }

    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await tap.counted { try await backing.insertSync(table: table, values: values) }
    }

    func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await tap.counted {
            try await backing.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
        }
    }

    @discardableResult
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await tap.counted { try await backing.deleteSync(table: table, where: predicate) }
    }
}
