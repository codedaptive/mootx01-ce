// CachingRowStore+TemporalQuery.swift
//
// As-of reads and the shared present/as-of query path with temporal cache
// key isolation.

import Foundation
import MootProductIdentity
import OSLog
import SubstrateTypes

private let cacheLogger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "PersistenceKit.CachingRowStore")

extension CachingRowStore {
    // MARK: — Temporal query

    /// Temporal query with cache isolation by AsOfCoordinate. A present
    /// read and an as-of snapshot read of the same row are distinct cache
    /// entries. Snapshot reads are never evicted by writes because the
    /// pinned snapshot data is immutable.
    public func query(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        asOf: AsOfCoordinate?
    ) async throws -> [StorageRow] {
        let coordinate = asOf ?? .present
        return try await temporalQuery(
            table: table, predicate: predicate,
            orderBy: orderBy, limit: limit, offset: offset,
            asOf: coordinate
        )
    }

    // MARK: — Internal query logic

    /// Shared implementation for both present and as-of queries with
    /// temporal cache key isolation.
    func temporalQuery(
        table: String,
        predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        asOf: AsOfCoordinate
    ) async throws -> [StorageRow] {
        // Cache lookups are only feasible for single-key UUID equality queries.
        // A transaction's view never reads or fills the cache.
        if config.enabled, !readsBypassCache, let key = extractKey(from: predicate) {
            let handle = RowHandle(table: table, key: key)
            let cacheKey = TemporalCacheKey(handle: handle, asOf: asOf)
            if let cached = await cache.get(cacheKey) {
                cacheLogger.debug("hit \(table)/\(key.uuidString)/\(String(describing: asOf))")
                return [cached]
            }
            // Recorded before the backing read: an eviction that runs while
            // the read is in flight (a write, or a block's end) cancels the
            // admission, so a row read before it is never cached after it.
            let generation = await cache.missGeneration()
            // Cache miss: execute the temporal query against the backing store.
            let rows: [StorageRow]
            switch asOf {
            case .present:
                rows = try await backing.query(
                    table: table, where: predicate,
                    orderBy: orderBy, limit: limit, offset: offset
                )
            case .asOf:
                rows = try await backing.query(
                    table: table, where: predicate,
                    orderBy: orderBy, limit: limit, offset: offset,
                    asOf: asOf
                )
            }
            if rows.count == 1 {
                await cache.admit(key: cacheKey, row: rows[0], ifGeneration: generation)
            }
            return rows
        }
        // All other predicates pass through; no query-result caching.
        switch asOf {
        case .present:
            return try await backing.query(
                table: table, where: predicate,
                orderBy: orderBy, limit: limit, offset: offset
            )
        case .asOf:
            return try await backing.query(
                table: table, where: predicate,
                orderBy: orderBy, limit: limit, offset: offset,
                asOf: asOf
            )
        }
    }
}
