// CachingRowStore+SyncWrites.swift
//
// Sync-tagged write paths of the caching decorator.

import Foundation
import SubstrateTypes

extension CachingRowStore {
    // MARK: — Sync-tagged write paths (CVK-ICLOUD P1-M1, I-10)
    // Delegate to the backing store's sync variants so the .syncApply origin
    // propagates through the chain without being silently dropped to .local.
    // Cache invalidation is identical to the ordinary write paths.

    public func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        let handle = try await backing.insertSync(table: table, values: values)
        if config.enabled {
            await invalidateParentChain(table: table, key: handle.key)
        }
        return handle
    }

    public func upsertSync(
        table: String,
        values: [String: TypedValue],
        conflictColumns: [String]
    ) async throws -> RowHandle {
        let handle = try await backing.upsertSync(
            table: table, values: values, conflictColumns: conflictColumns
        )
        if config.enabled {
            await cache.evictPresent(RowHandle(table: table, key: handle.key))
            await invalidateParentChain(table: table, key: handle.key)
        }
        return handle
    }

    public func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        let count = try await backing.deleteSync(table: table, where: predicate)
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
