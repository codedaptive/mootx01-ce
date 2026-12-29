// CacheActor.swift
//
// The actor that owns CachingRowStore's mutable hot-tier state.

import Foundation
import SubstrateTypes

/// Actor that owns all mutable hot-tier state: the entry dictionary,
/// the LRU access counter, and the running byte total.
///
/// Using an actor for the mutable state makes `CachingRowStore` Sendable
/// (a final class with all-Sendable stored properties) under Swift 6 strict
/// concurrency without any manual locking.
actor CacheActor {
    struct Entry {
        let row: StorageRow
        var accessOrder: Int   // higher = more recently accessed
        let byteSize: Int
    }

    let config: EstateCacheConfig
    var entries: [TemporalCacheKey: Entry] = [:]
    var accessCounter: Int = 0
    var totalBytes: Int = 0
    /// Counts invalidations only: write evictions, block-end evictions, and
    /// invalidator evictions. LRU capacity evictions do not change backing data,
    /// so they cannot make an in-flight read stale and do not bump this counter.
    /// A read that missed records it before its backing query (`missGeneration`)
    /// and admits only if no invalidation ran meanwhile
    /// (`admit(key:row:ifGeneration:)`), so a stale row never lands after invalidation.
    var generation: UInt64 = 0

    init(config: EstateCacheConfig) {
        self.config = config
    }
}
