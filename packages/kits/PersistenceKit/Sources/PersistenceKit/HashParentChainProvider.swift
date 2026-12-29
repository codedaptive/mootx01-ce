// HashParentChainProvider.swift

import Foundation

/// Callback that returns the Merkle containment parent chain for a row.
///
/// Returns `(parentNodeId, grandparentNodeId)` — the two ancestor IDs
/// needed for dirty-chain propagation. The consuming kit owns the
/// containment hierarchy; PersistenceKit just forwards the IDs in the
/// `DirtyChainEvent`. Returns nil when the row has no parent chain
/// (e.g. a root node or a table without Merkle rollup).
public typealias HashParentChainProvider = @Sendable (
    _ table: String,
    _ rowKey: RowKey
) -> (parentNodeId: UUID, grandparentNodeId: UUID)?
