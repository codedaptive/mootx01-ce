// CachingRowStore+Writes.swift
//
// RowStore write paths: each delegates to the backing store, then evicts
// the cache entries the write touched.

import Foundation
import SubstrateTypes

extension CachingRowStore {
    // MARK: — RowStore conformance

    public func insert(
        table: String,
        values: [String: TypedValue]
    ) async throws -> RowHandle {
        let handle = try await backing.insert(table: table, values: values)
        if config.enabled {
            await invalidateParentChain(table: table, key: handle.key)
        }
        return handle
    }

    public func upsert(
        table: String,
        values: [String: TypedValue],
        conflictColumns: [String]
    ) async throws -> RowHandle {
        let handle = try await backing.upsert(
            table: table, values: values, conflictColumns: conflictColumns
        )
        if config.enabled {
            await cache.evictPresent(RowHandle(table: table, key: handle.key))
            await invalidateParentChain(table: table, key: handle.key)
        }
        return handle
    }

    public func update(
        table: String,
        values: [String: TypedValue],
        where predicate: StoragePredicate
    ) async throws -> Int {
        let count = try await backing.update(
            table: table, values: values, where: predicate
        )
        if config.enabled, count > 0 {
            if let key = extractKey(from: predicate) {
                await cache.evictPresent(RowHandle(table: table, key: key))
                await invalidateParentChain(table: table, key: key)
            } else {
                await cache.evictAllPresent(table: table)
            }
        }
        return count
    }

    public func delete(
        table: String,
        where predicate: StoragePredicate
    ) async throws -> Int {
        let count = try await backing.delete(table: table, where: predicate)
        if config.enabled, count > 0 {
            if let key = extractKey(from: predicate) {
                await cache.evictPresent(RowHandle(table: table, key: key))
                await invalidateParentChain(table: table, key: key)
            } else {
                await cache.evictAllPresent(table: table)
            }
        }
        return count
    }
}
