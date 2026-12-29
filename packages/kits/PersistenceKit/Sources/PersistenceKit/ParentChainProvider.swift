// ParentChainProvider.swift
//
// The parent-chain callback a CachingRowStore calls on each write that
// changes rows while its cache is enabled.

import Foundation

/// Callback that maps a changed row to its Merkle-aggregate parent chain.
/// Returns RowHandles for each ancestor whose cached aggregate must be
/// invalidated (e.g. [room, wing, estate]). Returns nil or empty when no
/// chain invalidation is needed. PersistenceKit does not know the tree
/// shape — the consuming kit supplies this callback at construction time.
public typealias ParentChainProvider = @Sendable (String, RowKey) -> [RowHandle]
