// ExpungeFenceProbe+Rows.swift: the recording, refusing row store ExpungeFenceProbe hands out, for the CloudKit expunge fence suite.

import Foundation
import PersistenceKit

/// All predicate bindings, including table_name, not just the IN-list values.
private func fencePredicateBindings(_ predicate: StoragePredicate?) -> [TypedValue] {
    guard let predicate else { return [] }
    switch predicate {
    case .and(let children), .or(let children): return children.flatMap { fencePredicateBindings($0) }
    case .not(let child): return fencePredicateBindings(child)
    case .literal: return []
    case .eq(_, let value), .neq(_, let value), .lt(_, let value), .lte(_, let value),
         .gt(_, let value), .gte(_, let value): return [value]
    case .in(_, let values): return values
    case .like(_, let pattern, let escape): return [.text(pattern)] + (escape.map { [.text(String($0))] } ?? [])
    case .bitmaskAll(_, let mask), .bitmaskAny(_, let mask), .bitmaskNone(_, let mask): return [.int(mask)]
    case .bitwiseEq(_, let expected, let mask): return [.int(mask), .int(expected)]
    case .isTrue, .isFalse, .isNull, .isNotNull, .isText: return []
    }
}

extension ExpungeFenceProbe {
    struct Rows: RowStore {
        let base: any RowStore
        let state: ExpungeFenceProbeState
        let transactionID: UUID?
        let isolation: IsolationLevel?

        private func enter(_ call: RowOpCall.Call, predicate: StoragePredicate? = nil,
                           values: [String: TypedValue] = [:]) async throws {
            try await state.enter(call, transactionID: transactionID, isolation: isolation,
                                  bindings: fencePredicateBindings(predicate) + values.keys.sorted().compactMap { values[$0] })
        }

        func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try await enter(.init(table: table, op: .insert), values: values)
            return try await base.insert(table: table, values: values)
        }
        func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try await enter(.init(table: table, op: .upsert), values: values)
            return try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
        }
        func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
            try await enter(.init(table: table, op: .update), predicate: predicate, values: values)
            return try await base.update(table: table, values: values, where: predicate)
        }
        func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
            try await enter(.init(table: table, op: .delete), predicate: predicate)
            return try await base.delete(table: table, where: predicate)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?) async throws -> [StorageRow] {
            try await enter(.init(table: table, op: .query), predicate: predicate)
            return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
            try await enter(.init(table: table, op: .query), predicate: predicate)
            return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit,
                                        offset: offset, columns: columns)
        }
        func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                              limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
            try await enter(.init(table: table, op: .query), predicate: predicate)
            return try await base.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit,
                                                   offset: offset, columns: columns)
        }
        func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
            try await enter(.init(table: table, op: .count), predicate: predicate)
            return try await base.count(table: table, where: predicate)
        }
        func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try await enter(.init(table: table, op: .insertSync), values: values)
            return try await base.insertSync(table: table, values: values)
        }
        func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try await enter(.init(table: table, op: .upsertSync), values: values)
            return try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
        }
        func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
            try await enter(.init(table: table, op: .deleteSync), predicate: predicate)
            return try await base.deleteSync(table: table, where: predicate)
        }
    }
}
