import Foundation
import PersistenceKit
import SubstrateTypes

/// A drawer together with the validated root-to-room ancestry from one
/// immutable PersistenceKit inventory snapshot.
public struct LocusInventorySnapshotDrawer: Sendable, Equatable {
    public let drawer: Drawer
    /// Ordered as estate root, wing, then room.
    public let ancestry: [Node]

    public init(drawer: Drawer, ancestry: [Node]) {
        self.drawer = drawer
        self.ancestry = ancestry
    }
}
