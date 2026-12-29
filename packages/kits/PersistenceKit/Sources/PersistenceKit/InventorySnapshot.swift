// InventorySnapshot.swift
//
// Narrow, immutable inventory capture for the LocusKit drawers and nodes
// tables. The snapshot is deliberately a storage primitive: authorization,
// strict domain decoding, and state identity belong to its callers.

import Foundation
import SubstrateTypes

public struct InventorySnapshot: Sendable {
    public let drawers: [StorageRow]
    public let nodes: [StorageRow]

    public init(drawers: [StorageRow], nodes: [StorageRow]) {
        self.drawers = drawers
        self.nodes = nodes
    }
}
