// Storage+InventorySnapshot.swift
//
// Protocol defaults of `Storage.captureInventorySnapshot`.

import Foundation

public extension Storage {
    func captureInventorySnapshot() async throws -> InventorySnapshot {
        try await captureInventorySnapshot(limits: .production)
    }

    /// Third-party storage conformers must opt in to the strict snapshot
    /// contract explicitly. Retaining this default keeps the additive protocol
    /// requirement source-compatible while failing closed at the call site.
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        throw StorageError.featureGated(feature: "inventorySnapshot")
    }
}
