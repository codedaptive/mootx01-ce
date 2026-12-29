// CachingRowStore+Queries.swift
//
// RowStore read paths that are not as-of reads: present query, projected
// query, count and the lenient corpus scan.

import Foundation
import SubstrateTypes

extension CachingRowStore {
    public func query(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?
    ) async throws -> [StorageRow] {
        try await temporalQuery(
            table: table, predicate: predicate,
            orderBy: orderBy, limit: limit, offset: offset,
            asOf: .present
        )
    }

    /// Projected strict read: forwarded to the backing store with `columns`
    /// unchanged, and the backing store's narrowed rows are returned as they
    /// are. Without this override the protocol default would drop `columns`
    /// and return full rows, and the temporal path would admit them. The
    /// hot tier holds whole rows only: a narrowed row admitted under a key
    /// would later answer an unprojected read of that key with missing
    /// columns, so a projected read neither consults nor fills the cache.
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

    public func count(
        table: String,
        where predicate: StoragePredicate?
    ) async throws -> Int {
        try await backing.count(table: table, where: predicate)
    }

    public func countGrouped(
        table: String, groupBy: GroupKey, where predicate: StoragePredicate?
    ) async throws -> [RowGroupCount] {
        try await backing.countGrouped(table: table, groupBy: groupBy, where: predicate)
    }

    /// Lenient corpus scan: forwarded to the backing store so its per-row skip
    /// runs (SQLite and PostgreSQL skip one unreadable row and return the
    /// rest). Without this override the protocol default would run here and
    /// drop the whole scan on one unreadable row. The result is never admitted
    /// to the hot tier and no cached row answers it: a skip-corrupt result can
    /// be missing rows, so it must not stand as the complete answer for a key,
    /// and a corpus scan is not a single-key read the cache serves anyway.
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
}
