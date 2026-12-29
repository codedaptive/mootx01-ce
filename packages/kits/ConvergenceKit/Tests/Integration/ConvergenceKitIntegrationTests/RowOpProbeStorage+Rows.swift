// RowOpProbeStorage+Rows.swift: the recording, refusing row store RowOpProbeStorage hands out, for the Federation expunge fence suite.

import Foundation
import PersistenceKit

extension RowOpProbeStorage {
    struct Rows: RowStore {
        let base: any RowStore
        let refusals: Set<Call>
        let log: Log
        let transactionID: UUID?
        let isolation: IsolationLevel?

        private func check(_ table: String, _ op: Op) async throws {
            let call = Call(table: table, op: op)
            log.append(call, transactionID: transactionID, isolation: isolation)
            if refusals.contains(call) { throw RowOpProbeStorage.refusalError }
        }

        func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try await check(table, .insert); return try await base.insert(table: table, values: values)
        }
        func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try await check(table, .upsert)
            return try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
        }
        func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
            try await check(table, .update)
            return try await base.update(table: table, values: values, where: predicate)
        }
        func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
            try await check(table, .delete); return try await base.delete(table: table, where: predicate)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?) async throws -> [StorageRow] {
            try await check(table, .query)
            return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
            try await check(table, .query)
            return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit,
                                        offset: offset, columns: columns)
        }
        func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                              limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
            try await check(table, .query)
            return try await base.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit,
                                                   offset: offset, columns: columns)
        }
        func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
            try await check(table, .count); return try await base.count(table: table, where: predicate)
        }
        func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try await check(table, .insertSync); return try await base.insertSync(table: table, values: values)
        }
        func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try await check(table, .upsertSync)
            return try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
        }
        func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
            try await check(table, .deleteSync); return try await base.deleteSync(table: table, where: predicate)
        }
    }
}
