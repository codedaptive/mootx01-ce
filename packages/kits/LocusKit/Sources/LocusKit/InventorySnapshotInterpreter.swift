import Foundation
import PersistenceKit
import SubstrateTypes

/// The LocusKit authority for interpreting raw, immutable inventory rows.
///
/// Inventory callers must use this instead of `DrawerStore` scan APIs: those
/// APIs may intentionally skip corrupt corpus rows and cannot guarantee that
/// drawers and nodes came from the same storage snapshot.
public enum LocusInventorySnapshotInterpreter {
    public static func decode(_ snapshot: InventorySnapshot) throws -> LocusInventorySnapshot {
        let nodes = try snapshot.nodes.map { try decodeNode($0) }
        let nodeByID = try indexNodes(nodes)
        try validateNodes(nodes, nodeByID: nodeByID)

        var seenDrawerIDs = Set<UUID>()
        let drawers = try snapshot.drawers.map { row -> LocusInventorySnapshotDrawer in
            let drawer = try decodeDrawer(row)
            guard let drawerID = UUID(uuidString: drawer.id) else {
                throw corrupt("drawers", "id", "must be a UUID")
            }
            guard seenDrawerIDs.insert(drawerID).inserted else {
                throw corrupt("drawers", "id", "duplicates another drawer row")
            }
            let ancestry = try ancestry(for: drawer, nodes: nodeByID)
            if drawer.tombstonedAt == nil, ancestry.contains(where: { !$0.isActive }) {
                throw LocusInventorySnapshotError.invalidTopology(reason: "live drawer \(drawerID) has tombstoned ancestry")
            }
            return .init(drawer: drawer, ancestry: ancestry)
        }
        return .init(drawers: drawers)
    }

    private static func indexNodes(_ nodes: [Node]) throws -> [UUID: Node] {
        var result: [UUID: Node] = [:]
        for node in nodes {
            guard result[node.id] == nil else {
                throw corrupt("nodes", "id", "duplicates another node row")
            }
            result[node.id] = node
        }
        return result
    }

    private static func validateNodes(_ nodes: [Node], nodeByID: [UUID: Node]) throws {
        let roots = nodes.filter { $0.depth == 0 }
        guard roots.count == 1, roots[0].parentId == nil, roots[0].isActive else {
            throw LocusInventorySnapshotError.invalidTopology(reason: "inventory must contain exactly one active root node")
        }
        var activeNames = Set<String>()
        for node in nodes {
            // 0 estate, 1 wing, 2 room, 3 chest (ADR-026, spec § 12).
            guard (0...NodeStore.chestDepth).contains(node.depth) else {
                throw LocusInventorySnapshotError.invalidTopology(reason: "node \(node.id) has unsupported depth \(node.depth)")
            }
            guard !node.displayName.isEmpty,
                  node.lookupName == Node.normalizeLookupName(node.displayName) else {
                throw LocusInventorySnapshotError.invalidTopology(reason: "node \(node.id) has invalid names")
            }
            guard node.lifecycle == 0 || node.lifecycle == 1 else {
                throw LocusInventorySnapshotError.invalidTopology(reason: "node \(node.id) has invalid lifecycle")
            }
            if node.isActive {
                guard node.tombstonedHlc == nil, node.tombstonedAt == nil else {
                    throw LocusInventorySnapshotError.invalidTopology(reason: "active node \(node.id) has tombstone fields")
                }
            } else {
                guard node.tombstonedHlc != nil, node.tombstonedAt != nil else {
                    throw LocusInventorySnapshotError.invalidTopology(reason: "tombstoned node \(node.id) lacks tombstone fields")
                }
            }
            if let parentID = node.parentId {
                guard let parent = nodeByID[parentID], parent.depth + 1 == node.depth else {
                    throw LocusInventorySnapshotError.invalidTopology(reason: "node \(node.id) has invalid parent ancestry")
                }
                if node.isActive {
                    let key = "\(parentID.uuidString.lowercased())\u{0}\(node.lookupName)"
                    guard activeNames.insert(key).inserted else {
                        throw LocusInventorySnapshotError.invalidTopology(reason: "active siblings duplicate a lookup name")
                    }
                }
            } else if node.depth != 0 {
                throw LocusInventorySnapshotError.invalidTopology(reason: "non-root node \(node.id) lacks a parent")
            }
            try validateNoCycle(from: node, nodeByID: nodeByID)
        }
    }

    private static func validateNoCycle(from node: Node, nodeByID: [UUID: Node]) throws {
        var current: Node? = node
        var seen = Set<UUID>()
        while let value = current {
            guard seen.insert(value.id).inserted else {
                throw LocusInventorySnapshotError.invalidTopology(reason: "node ancestry contains a cycle")
            }
            current = value.parentId.flatMap { nodeByID[$0] }
        }
    }

    private static func ancestry(for drawer: Drawer, nodes: [UUID: Node]) throws -> [Node] {
        // The parent is a room, or a chest under a room (ADR-026, spec § 12).
        // Chests are internal, so the reported ancestry is root, wing, room
        // either way. A chest's own lifecycle is not checked here: the room's
        // is, through the ancestry check in `decode`, because a chest is only
        // tombstoned by a re-bin that moved every drawer out of it.
        guard let parentID = UUID(uuidString: drawer.parentNodeId),
              let parent = nodes[parentID] else {
            throw LocusInventorySnapshotError.invalidTopology(reason: "drawer \(drawer.id) does not resolve to room, wing, and root")
        }
        let roomID: UUID
        if parent.depth == NodeStore.chestDepth, let chestRoom = parent.parentId {
            roomID = chestRoom
        } else {
            roomID = parentID
        }
        guard let room = nodes[roomID], room.depth == 2,
              let wingID = room.parentId, let wing = nodes[wingID], wing.depth == 1,
              let rootID = wing.parentId, let root = nodes[rootID], root.depth == 0,
              root.parentId == nil else {
            throw LocusInventorySnapshotError.invalidTopology(reason: "drawer \(drawer.id) does not resolve to room, wing, and root")
        }
        return [root, wing, room]
    }
}
