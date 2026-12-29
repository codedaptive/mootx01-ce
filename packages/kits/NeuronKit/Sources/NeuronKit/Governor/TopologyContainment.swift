// TopologyContainment.swift
//
// The wings, rooms and chest groups of the topology snapshot, and where each drawer sits among them.

import GeniusLocusKit
import LocusKit

/// The snapshot's containment arrays, built from GLK's estate node tree and
/// the snapshot's drawer rows, in the tree's pre-order.
///
/// Each chest gives its drawers (every row whose lowercased `parentNodeId` is
/// the chest id, tombstoned rows included) sorted by drawer id and cut into
/// groups of at most `topologyChestGroupCapacity`; a chest with no drawers
/// gives one empty group. A room numbers its groups from 0 across its chests in
/// tree order. Drawers filed directly on a room form no group.
///
/// A room's `liveDrawerCount` is the number of live drawers (`isTopologyDead`
/// false) placed in it, filed directly or in one of its chests; a wing's is the
/// sum of its rooms' counts. A wing's or room's id, hidden flag and name, and a
/// room's wing id, are GLK's.
struct TopologyContainment {
    /// Where one drawer sits: its room, and its chest group when a chest holds it.
    struct Placement: Equatable {
        let roomId: String
        let chestGroupId: String?
    }

    /// The most drawers one chest group holds: a chest's capacity, at or above
    /// which GLK rebins it (R-361).
    static let topologyChestGroupCapacity = 500

    private(set) var wings: [TopologySnapshotContainer] = []
    private(set) var rooms: [TopologySnapshotContainer] = []
    private(set) var chestGroups: [TopologySnapshotChestGroup] = []
    /// Keyed by drawer id as stored. A drawer whose parent is no room or chest
    /// of the tree has no entry.
    private(set) var placements: [String: Placement] = [:]

    init(tree: EstateNodeTree, drawers: [Drawer]) {
        let byParent = Dictionary(grouping: drawers) { $0.parentNodeId.lowercased() }
        var nextOrdinal: [String: Int] = [:]
        var roomLive: [String: Int] = [:]
        for node in tree.nodes {
            let held = byParent[node.id] ?? []
            switch node.kind {
            case .wing:
                break
            case .room:
                roomLive[node.id, default: 0] += held.filter { !$0.isTopologyDead }.count
                for drawer in held {
                    placements[drawer.id] = Placement(roomId: node.id, chestGroupId: nil)
                }
            case .chest:
                roomLive[node.parentId, default: 0] += held.filter { !$0.isTopologyDead }.count
                appendGroups(of: node, held: held, nextOrdinal: &nextOrdinal[node.parentId, default: 0])
            }
        }
        rooms = tree.nodes.filter { $0.kind == .room }.map {
            Self.container($0, wingId: $0.parentId, live: roomLive[$0.id] ?? 0)
        }
        var wingLive: [String: Int] = [:]
        for room in rooms {
            wingLive[room.wingId ?? "", default: 0] += room.liveDrawerCount
        }
        wings = tree.nodes.filter { $0.kind == .wing }.map {
            Self.container($0, wingId: nil, live: wingLive[$0.id] ?? 0)
        }
    }

    private static func container(_ node: EstateTreeNode, wingId: String?, live: Int) -> TopologySnapshotContainer {
        TopologySnapshotContainer(id: node.id, wingId: wingId, liveDrawerCount: live,
                                  hidden: node.isHidden, name: node.displayName)
    }

    private mutating func appendGroups(of chest: EstateTreeNode, held: [Drawer], nextOrdinal: inout Int) {
        let sorted = held.sorted { $0.id < $1.id }
        let capacity = Self.topologyChestGroupCapacity
        for start in stride(from: 0, to: max(sorted.count, 1), by: capacity) {
            let group = sorted[start..<min(start + capacity, sorted.count)]
            let id = "\(chest.parentId)/\(nextOrdinal)"
            nextOrdinal += 1
            chestGroups.append(TopologySnapshotChestGroup(
                id: id, roomId: chest.parentId,
                liveDrawerCount: group.filter { !$0.isTopologyDead }.count,
                hidden: chest.isHidden))
            for drawer in group {
                placements[drawer.id] = Placement(roomId: chest.parentId, chestGroupId: id)
            }
        }
    }
}
