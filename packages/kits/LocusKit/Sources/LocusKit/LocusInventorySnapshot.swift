import Foundation
import PersistenceKit
import SubstrateTypes

/// Strictly decoded LocusKit inventory state. The source rows are not kept.
public struct LocusInventorySnapshot: Sendable, Equatable {
    public let drawers: [LocusInventorySnapshotDrawer]

    public init(drawers: [LocusInventorySnapshotDrawer]) {
        self.drawers = drawers
    }
}
