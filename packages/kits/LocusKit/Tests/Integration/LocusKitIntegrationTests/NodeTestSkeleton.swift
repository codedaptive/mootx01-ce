import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
@testable import LocusKit

/// Test helper for the containment-tree tests: a root node, one wing, and one
/// room, so tests do not build the tree by hand.
enum NodeTestSkeleton {

    struct Skeleton {
        let store: NodeStore
        let root: Node
        let wing: Node
        let room: Node
    }

    /// Stand up a fresh SQLite-backed NodeStore holding a root, one wing, and one room.
    static func make(
        wingName: String = "Default Wing",
        roomName: String = "Default Room",
        now: Date = Date(timeIntervalSince1970: 1000)
    ) async throws -> Skeleton {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        try await storage.open(schema: LocusKitSchema.schema)
        let store = NodeStore(storage: storage)

        let root = try await store.createRoot(displayName: "Estate", now: now)
        let wing = try await store.createNode(
            displayName: wingName, parentId: root.id,
            now: Date(timeIntervalSince1970: now.timeIntervalSince1970 + 1))
        let room = try await store.createNode(
            displayName: roomName, parentId: wing.id,
            now: Date(timeIntervalSince1970: now.timeIntervalSince1970 + 2))

        return Skeleton(store: store, root: root, wing: wing, room: room)
    }
}
