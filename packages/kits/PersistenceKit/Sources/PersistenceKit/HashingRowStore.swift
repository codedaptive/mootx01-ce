// HashingRowStore.swift
//
// Decorator that intercepts RowStore writes (insert, update, upsert)
// and computes a ContentHash for rows in hashable tables. Emits a
// DirtyChainEvent carrying the three-identifier Merkle containment
// chain so downstream consumers (Merkle rollup, cache invalidation)
// can incrementally re-root without a full-tree scan.
//
// PersistenceKit does not depend on SubstrateLib or SubstrateKernel.
// The hash function is a callback (`ContentHashProvider`) injected at
// construction time — the consuming kit (e.g. LocusKit) imports
// SubstrateLib and supplies `MerkleHash.leaf` or an accelerated kernel
// dispatch. This keeps PersistenceKit kernel-agnostic: the accelerated
// SHA-256 path (CryptoKit on Apple, sha2 on Rust) lives in the callback
// supplier, not here.
//
// Decorator chain: caller → HashingRowStore → CachingRowStore → backend.

import Foundation
import SubstrateTypes

/// A `RowStore` decorator that intercepts writes to hashable tables,
/// computes a ContentHash via a caller-supplied callback, and emits
/// `DirtyChainEvent` notifications to registered observers.
///
/// Writes to non-hashable tables pass through unmodified.
/// Read operations (query, count) delegate directly to the backing store.
public final class HashingRowStore: RowStore, @unchecked Sendable {
    let backing: any RowStore
    let config: HashOnWriteConfig
    let observerRegistry: ObserverRegistryRef?

    /// Reference to the observer registry for dirty-chain event delivery.
    /// Weakly typed to avoid circular module dependencies — the
    /// InMemory observer registry is the only live implementation.
    /// When nil, dirty-chain events are computed but not delivered
    /// (useful for backends without observer support, e.g. SQLite).
    public typealias ObserverRegistryRef = @Sendable (DirtyChainEvent) async -> Void

    /// Designated initialiser.
    ///
    /// - Parameters:
    ///   - backing: The `RowStore` to wrap (typically a `CachingRowStore`
    ///     or a raw backend).
    ///   - config: Hash-on-write configuration with hashable table set,
    ///     hash provider callback, and parent chain provider callback.
    ///   - dirtyChainSink: Optional async closure that delivers
    ///     `DirtyChainEvent` to observers. Pass the InMemory observer
    ///     registry's `notifyDirtyChain` method. Pass nil for backends
    ///     that don't support observation.
    public init(
        backing: any RowStore,
        config: HashOnWriteConfig,
        dirtyChainSink: ObserverRegistryRef? = nil
    ) {
        self.backing = backing
        self.config = config
        self.observerRegistry = dirtyChainSink
    }
}
