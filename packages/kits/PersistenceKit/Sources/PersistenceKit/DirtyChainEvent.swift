// DirtyChainEvent.swift
//
// A dirty-chain notification delivered by StorageObserver.observeDirtyChain.

import Foundation
import SubstrateTypes

/// A dirty-chain notification emitted by the hash-on-write hook.
///
/// When a row in a hashable table is written (insert, update, or upsert),
/// the `HashingRowStore` computes the row's content hash and emits this
/// event carrying the three-identifier dirty chain: the changed row's UUID
/// and its two ancestors in the Merkle containment hierarchy. These IDs are
/// the minimum payload for dirty-chain incremental re-rooting.
///
/// PersistenceKit does not assign meaning to the parent IDs — the consuming
/// kit's `ParentChainProvider` callback supplies them. A consumer that has
/// no parent chain (or whose table is not hashable) never sees this event.
///
/// Consumed by:
/// - CachingRowStore to invalidate cached Merkle roots
/// - Merkle rollup to recompute affected subtrees
public struct DirtyChainEvent: Sendable {
    /// The row that was written. Named `changedRowId` (not `changedDrawerId`)
    /// because PersistenceKit operates on generic rows — LocusKit maps this
    /// to drawer/node semantics at its own layer.
    public let changedRowId: UUID
    /// The immediate parent node in the containment hierarchy.
    public let parentNodeId: UUID
    /// The grandparent node in the containment hierarchy.
    public let grandparentNodeId: UUID
    /// The content hash computed by the hash-on-write hook.
    public let contentHash: ContentHash
    /// The table the row belongs to.
    public let table: String

    public init(
        changedRowId: UUID,
        parentNodeId: UUID,
        grandparentNodeId: UUID,
        contentHash: ContentHash,
        table: String
    ) {
        self.changedRowId = changedRowId
        self.parentNodeId = parentNodeId
        self.grandparentNodeId = grandparentNodeId
        self.contentHash = contentHash
        self.table = table
    }
}
