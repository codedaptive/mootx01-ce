// CachingRowStore+Invalidation.swift
//
// External, whole-cache and parent-chain invalidation, and the warm-row
// test seam.

import Foundation
import SubstrateTypes

extension CachingRowStore {
    // MARK: — External invalidation

    /// Invalidate cached present-read entries. Called by `CacheInvalidator`
    /// when an external write arrives via `StorageObserver`. Pass `key: nil`
    /// when the change has no specific row identity (e.g. a bulk update) to
    /// evict all present entries for the table.
    ///
    /// Snapshot-read entries (.asOf(hlc)) are never evicted because the
    /// pinned snapshot data is immutable — the GC pin prevents vacuum.
    public func invalidate(table: String, key: RowKey?) async {
        guard config.enabled else { return }
        if let key {
            await cache.evictPresent(RowHandle(table: table, key: key))
            await invalidateParentChain(table: table, key: key)
        } else {
            await cache.evictAllPresent(table: table)
        }
    }

    public func invalidateAllPresent() async {
        guard config.enabled else { return }
        await cache.evictAllPresent()
    }

    /// Test seam: whether the present-read entry for row `key` of `table` is
    /// held in the hot tier. Present tier only: as-of entries are not reported.
    /// Does not refresh the entry's LRU position. Not part of the production
    /// surface; the backend tests use it to assert that a row is warm.
    package func isCached(table: String, key: RowKey) async -> Bool {
        await cache.isCachedPresent(RowHandle(table: table, key: key))
    }

    // MARK: — Parent-chain invalidation

    /// Evict cached Merkle-aggregate entries for every node in the
    /// parent chain of the changed row. The chain is supplied by the
    /// kit-registered callback; if no callback is registered, this
    /// is a no-op (backward-compatible for non-Merkle tables).
    func invalidateParentChain(table: String, key: RowKey) async {
        guard let provider = parentChainProvider else { return }
        let chain = provider(table, key)
        for parentHandle in chain {
            await cache.evictPresent(parentHandle)
        }
    }
}
