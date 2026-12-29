// EstateNodeTreeAssembler.swift: builds `EstateNodeTree` from gathered
// per-container tallies, with no storage access.
// Covered by EstateNodeTreeAssemblerTests.

/// Sums per-container tallies up the tree and applies the hidden and naming
/// rules. A node is hidden exactly when its subtree holds no visible drawer.
/// Counts are summed as given: never capped at chest capacity, never split
/// (S-517 item 2).
enum EstateNodeTreeAssembler {
    /// One container's live drawers and how many of them are visible
    /// (bulk-exportable), both taken from the same rows.
    struct Tally: Equatable {
        let live: Int
        let visible: Int

        static let zero = Tally(live: 0, visible: 0)

        static func + (lhs: Tally, rhs: Tally) -> Tally {
            Tally(live: lhs.live + rhs.live, visible: lhs.visible + rhs.visible)
        }
    }

    struct Chest {
        let id: String
        let tally: Tally
    }

    struct Room {
        let id: String
        let name: String
        /// The drawers filed directly on the room.
        let direct: Tally
        let chests: [Chest]

        var subtree: Tally { chests.reduce(direct) { $0 + $1.tally } }
    }

    struct Wing {
        let id: String
        let name: String
        let rooms: [Room]

        var subtree: Tally { rooms.reduce(.zero) { $0 + $1.subtree } }
    }

    /// The tree in pre-order: each wing, then each of its rooms, each room
    /// followed by its chests.
    static func assemble(rootId: String, wings: [Wing]) -> EstateNodeTree {
        var nodes: [EstateTreeNode] = []
        for wing in wings {
            nodes.append(node(id: wing.id, parentId: rootId, kind: .wing, depth: 1,
                              tally: wing.subtree, name: wing.name, direct: nil))
            for room in wing.rooms {
                nodes.append(node(id: room.id, parentId: wing.id, kind: .room, depth: 2,
                                  tally: room.subtree, name: room.name, direct: directGroup(room.direct)))
                nodes += room.chests.map {
                    node(id: $0.id, parentId: room.id, kind: .chest, depth: 3,
                         tally: $0.tally, name: nil, direct: nil)
                }
            }
        }
        return EstateNodeTree(rootId: rootId, nodes: nodes)
    }

    private static func node(
        id: String, parentId: String, kind: EstateTreeNodeKind, depth: Int,
        tally: Tally, name: String?, direct: EstateTreeDrawerGroup?
    ) -> EstateTreeNode {
        let hidden = tally.visible == 0
        return EstateTreeNode(
            id: id, parentId: parentId, depth: depth, kind: kind,
            liveDrawerCount: tally.live, isHidden: hidden,
            displayName: hidden ? nil : name, directDrawers: direct)
    }

    private static func directGroup(_ tally: Tally) -> EstateTreeDrawerGroup? {
        guard tally.live > 0 else { return nil }
        return EstateTreeDrawerGroup(liveDrawerCount: tally.live, isHidden: tally.visible == 0)
    }
}
