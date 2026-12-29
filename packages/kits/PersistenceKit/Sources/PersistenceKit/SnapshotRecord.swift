// SnapshotRecord.swift
//
// A snapshot registry row: WHEN a snapshot was taken (`SnapshotRegistryOps`).

import Foundation
import SubstrateTypes

/// A row in the `snapshot_registry` table.
public struct SnapshotRecord: Sendable, Equatable {
    public let snapshotId: SnapshotId
    public let hlc: HLC
    public let label: String?
    public let createdAt: Date

    public init(snapshotId: SnapshotId, hlc: HLC, label: String?, createdAt: Date) {
        self.snapshotId = snapshotId
        self.hlc = hlc
        self.label = label
        self.createdAt = createdAt
    }
}
