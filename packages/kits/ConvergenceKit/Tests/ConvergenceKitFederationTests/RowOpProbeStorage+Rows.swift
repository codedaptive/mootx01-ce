// RowOpProbeStorage.Rows: the row store that logs, gates and refuses each row operation.

import Foundation
@testable import ConvergenceKitFederation
@testable import ConvergenceKit
import SubstrateTypes
import PersistenceKit

extension RowOpProbeStorage {
    struct Rows: RowStore {
        let base: any RowStore
        let refusals: Set<Call>
        let refusal: Refusal
        let gate: Gate?
        let log: Log
        let transactionID: UUID?
        let isolation: IsolationLevel?

        private func check(_ table: String, _ op: Op, predicate: StoragePredicate? = nil,
                           values: [String: TypedValue] = [:]) async throws {
            let call = Call(table: table, op: op)
            log.append(call, transactionID: transactionID, isolation: isolation,
                       bindings: fencePredicateBindings(predicate) + values.keys.sorted().compactMap { values[$0] })
            await gate?.pass(call)
            if refusals.contains(call) { throw refusal.error }
        }

        func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try await check(table, .insert, values: values); return try await base.insert(table: table, values: values)
        }
        func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try await check(table, .upsert, values: values)
            return try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
        }
        func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
            try await check(table, .update, predicate: predicate, values: values)
            return try await base.update(table: table, values: values, where: predicate)
        }
        func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
            try await check(table, .delete, predicate: predicate); return try await base.delete(table: table, where: predicate)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?) async throws -> [StorageRow] {
            try await check(table, .query, predicate: predicate)
            return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
            try await check(table, .query, predicate: predicate)
            return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit,
                                        offset: offset, columns: columns)
        }
        func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                              limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
            try await check(table, .query, predicate: predicate)
            return try await base.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit,
                                                   offset: offset, columns: columns)
        }
        func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
            try await check(table, .count, predicate: predicate); return try await base.count(table: table, where: predicate)
        }
        func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try await check(table, .insertSync, values: values); return try await base.insertSync(table: table, values: values)
        }
        func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try await check(table, .upsertSync, values: values)
            return try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
        }
        func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
            try await check(table, .deleteSync, predicate: predicate); return try await base.deleteSync(table: table, where: predicate)
        }
    }
}
