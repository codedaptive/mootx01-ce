// SensitivityOutboundTests+FaultingRows.swift
//
// A row store for SensitivityOutboundTests whose reads on a ReadFault's table throw once armed.

import Foundation
import os
import Testing
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
@testable import LocusKit

extension SensitivityOutboundTests {
    /// A row store whose reads on the fault's table throw once armed; writes forward.
    struct FaultingRows: RowStore {
        let base: any RowStore
        let fault: ReadFault

        func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try await base.insert(table: table, values: values)
        }
        func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
        }
        func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
            try await base.update(table: table, values: values, where: predicate)
        }
        func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
            try await base.delete(table: table, where: predicate)
        }
        func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try await base.insertSync(table: table, values: values)
        }
        func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
        }
        func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
            try await base.deleteSync(table: table, where: predicate)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?) async throws -> [StorageRow] {
            try fault.check(table)
            return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
            try fault.check(table)
            return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit,
                                        offset: offset, columns: columns)
        }
        func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                              limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
            try fault.check(table)
            return try await base.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit,
                                                   offset: offset, columns: columns)
        }
        func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
            try fault.check(table)
            return try await base.count(table: table, where: predicate)
        }
    }
}
