// GCPin.swift
//
// GC pin via snapshot-registry minimum HLC.
//
// The maintenance vacuum must not delete tombstoned/superseded rows
// that are newer than the oldest live snapshot's HLC. This module
// provides the "minimum retainable HLC" query: the HLC of the first
// record of `SnapshotRegistryOps.listSnapshots`, which orders by full HLC
// (physical_time, logical_count, node_id). When no snapshots exist, returns
// nil — meaning all rows are vacuumable. It reads the whole registry, so a
// corrupt stored value in any row throws `StorageError.corruptStoredValue`.

import Foundation
import SubstrateTypes

// MARK: - GC Pin

/// GC pin queries on the snapshot registry.
public enum GCPin {

    /// Returns the minimum HLC across all snapshots (the GC pin boundary):
    /// the HLC of the first record of `SnapshotRegistryOps.listSnapshots`,
    /// which is ordered on the full HLC (physical, logical, node).
    /// Rows with HLC >= this value must not be vacuumed.
    /// Returns nil only when the registry is empty (all rows are vacuumable).
    ///
    /// - Throws: whatever `listSnapshots` throws:
    ///   `StorageError.corruptStoredValue` for a corrupt stored value in any
    ///   registry row.
    public static func minimumRetainableHlc(
        rowStore: any RowStore
    ) async throws -> HLC? {
        try await SnapshotRegistryOps.listSnapshots(rowStore: rowStore).first?.hlc
    }

    /// Check whether a row at the given HLC is pinned (must not be vacuumed).
    /// A row is pinned if its HLC >= the minimum retainable HLC, in full
    /// HLC order (`HLC`'s `Comparable`: physical, logical, node).
    /// When no snapshots exist, nothing is pinned (returns false).
    /// Throws what `minimumRetainableHlc` throws.
    public static func isPinned(
        rowStore: any RowStore,
        rowHlc: HLC
    ) async throws -> Bool {
        guard let minHlc = try await minimumRetainableHlc(rowStore: rowStore) else {
            return false
        }
        // Pinned if the row's HLC is at or after the oldest snapshot's HLC.
        return rowHlc >= minHlc
    }
}
