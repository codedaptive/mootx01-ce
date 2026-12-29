// HashingRowStore+Reads.swift
//
// HashingRowStore pass-throughs: delete and every read go straight to the
// backing store.

import Foundation

extension HashingRowStore {
    // MARK: - Read pass-through

    public func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await backing.delete(table: table, where: predicate)
    }

    public func query(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?
    ) async throws -> [StorageRow] {
        try await backing.query(
            table: table, where: predicate,
            orderBy: orderBy, limit: limit, offset: offset)
    }

    public func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await backing.count(table: table, where: predicate)
    }

    public func countGrouped(
        table: String, groupBy: GroupKey, where predicate: StoragePredicate?
    ) async throws -> [RowGroupCount] {
        try await backing.countGrouped(table: table, groupBy: groupBy, where: predicate)
    }

    public func querySkipCorrupt(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        columns: [String]?
    ) async throws -> (rows: [StorageRow], skipped: Int) {
        try await backing.querySkipCorrupt(
            table: table, where: predicate,
            orderBy: orderBy, limit: limit, offset: offset,
            columns: columns)
    }

    public func query(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        columns: [String]?
    ) async throws -> [StorageRow] {
        try await backing.query(
            table: table, where: predicate,
            orderBy: orderBy, limit: limit, offset: offset,
            columns: columns)
    }
}
