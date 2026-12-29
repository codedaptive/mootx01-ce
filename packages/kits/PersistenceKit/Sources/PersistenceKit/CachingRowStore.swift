// CachingRowStore.swift
//
// Cache decorator for any `RowStore`. Wraps a backing store and serves
// frequently-accessed rows from an in-memory hot tier.
//
// Cache key: (table, UUID key, AsOfCoordinate). A present read and an
// as-of snapshot read of the same row are distinct cache entries per
// node-tree integrity. Snapshot reads (.asOf(hlc)) against pinned immutable
// views are safely cacheable because the GC pin prevents
// vacuum of pinned rows. Present reads remain invalidation-driven.
//
// Parent-chain callback: when a write mutates a hashable row, the
// optional parentChainProvider returns the Merkle-aggregate parent
// chain (e.g. drawer→room→wing). CachingRowStore evicts cached
// aggregates for every node in the chain.
//
// Sensitivity gate: rows whose `provenance` column encodes a sensitivity
// level above the configured threshold — or equal to Secret (ordinal 3) —
// are never admitted. If `provenance` is absent the row caches normally.
// If `provenance` is present but unparseable, or uses an unrecognised bit
// pattern, the row is rejected (fail closed).
//
// The sensitivity encoding follows the provenance bitmap spec (cookbook §2.5 v0.6):
//   field = (raw_int64 >> 30) & 0x3F   (6-bit field in bits [35:30])
//   raw 0 = Normal, 16 = Elevated, 32 = Restricted, 48 = Secret (scale-gapped)
// EstateCacheConfig.sensitivityThreshold stores an ordinal (0=Normal, 1=Elevated,
// 2=Restricted); the gate maps scale-gapped raw values to ordinals before comparing.
//
// LRU eviction fires when the estimated hot-tier byte size exceeds
// `config.ceilingBytes`. A ceiling of 0 means no limit.
//
// Transparency guarantee: every operation returns results identical to the
// unwrapped backing store. The cache only affects latency.

import Foundation
import SubstrateTypes

/// A `RowStore` decorator that adds an in-memory LRU hot tier with
/// sensitivity-gated admission. Wraps any conforming `RowStore`.
///
/// Pass `config: .disabled` for a zero-overhead transparent passthrough.
public final class CachingRowStore: RowStore, Sendable {
    let backing: any RowStore
    let config: EstateCacheConfig
    let parentChainProvider: ParentChainProvider?
    // All mutable hot-tier state lives in the actor; the final class is
    // therefore Sendable (all stored properties are themselves Sendable).
    let cache: CacheActor
    /// True for a transaction's view (`transactionView(of:)`): reads go to
    /// the backing store and never touch the shared cache. A read inside an
    /// open transaction can return the transaction's own uncommitted row, so
    /// it must not be admitted to a cache other readers share; and a cached
    /// entry may predate the transaction's own write to that row, so it must
    /// not be served to the transaction either.
    let readsBypassCache: Bool

    /// Designated initialiser.
    ///
    /// - Parameters:
    ///   - backing: The `RowStore` to wrap.
    ///   - config:  Cache configuration. Pass `.disabled` to make this
    ///              decorator a transparent pass-through.
    ///   - parentChainProvider: Optional callback that returns the
    ///     Merkle-aggregate parent chain for a changed row. When set,
    ///     writes evict cached aggregates for every node in the chain.
    ///     Pass nil for tables without Merkle rollup.
    public init(
        backing: any RowStore,
        config: EstateCacheConfig,
        parentChainProvider: ParentChainProvider? = nil
    ) {
        self.backing = backing
        self.config = config
        self.parentChainProvider = parentChainProvider
        self.cache = CacheActor(config: config)
        self.readsBypassCache = false
    }

    /// A view over another backing store that shares this decorator's cache,
    /// configuration and parent-chain provider. Used for a transaction's view.
    init(
        backing: any RowStore,
        sharing source: CachingRowStore,
        readsBypassCache: Bool
    ) {
        self.backing = backing
        self.config = source.config
        self.parentChainProvider = source.parentChainProvider
        self.cache = source.cache
        self.readsBypassCache = readsBypassCache
    }
}
