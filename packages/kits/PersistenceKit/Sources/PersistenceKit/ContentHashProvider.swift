// ContentHashProvider.swift

import Foundation
import SubstrateTypes

/// Callback that computes a ContentHash for a row's values.
///
/// The supplier (typically LocusKit) imports SubstrateLib and calls
/// `MerkleHash.leaf` or an accelerated kernel variant. PersistenceKit
/// stores the result and emits a `DirtyChainEvent` — it never imports
/// a hash implementation directly.
///
/// - Parameters:
///   - table: The table name the row belongs to.
///   - rowKey: The primary key of the row being written.
///   - values: The row's column values at the point of write.
/// - Returns: The computed ContentHash for the row.
public typealias ContentHashProvider = @Sendable (
    _ table: String,
    _ rowKey: RowKey,
    _ values: [String: TypedValue]
) -> ContentHash
