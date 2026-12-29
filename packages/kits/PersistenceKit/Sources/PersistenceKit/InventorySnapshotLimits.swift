// InventorySnapshotLimits.swift
//
// The row and byte limits of an `InventorySnapshot` capture.

import Foundation

public struct InventorySnapshotLimits: Sendable, Equatable {
    public static let production = InventorySnapshotLimits(
        maxRowsPerTable: 250_000,
        maxSerializedBytes: 128 * 1024 * 1024
    )

    public let maxRowsPerTable: Int
    public let maxSerializedBytes: Int

    public init(maxRowsPerTable: Int, maxSerializedBytes: Int) {
        precondition(maxRowsPerTable > 0 && maxRowsPerTable <= Self.productionRowLimit)
        precondition(maxSerializedBytes > 0 && maxSerializedBytes <= Self.productionByteLimit)
        self.maxRowsPerTable = maxRowsPerTable
        self.maxSerializedBytes = maxSerializedBytes
    }

    private static let productionRowLimit = 250_000
    private static let productionByteLimit = 128 * 1024 * 1024
}
