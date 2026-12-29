import Foundation
import GeniusLocusKit
import LocusKit
import Testing
@testable import NeuronKit

private let splitRows = [
    SplitRow(first: 0, groups: [
        TopologySnapshotChestGroup(id: "r/0", roomId: "r", liveDrawerCount: 0, hidden: false),
        TopologySnapshotChestGroup(id: "r/1", roomId: "r", liveDrawerCount: 1, hidden: true)]),
    SplitRow(first: 500, groups: [
        TopologySnapshotChestGroup(id: "r/0", roomId: "r", liveDrawerCount: 500, hidden: false),
        TopologySnapshotChestGroup(id: "r/1", roomId: "r", liveDrawerCount: 1, hidden: true)]),
    SplitRow(first: 501, groups: [
        TopologySnapshotChestGroup(id: "r/0", roomId: "r", liveDrawerCount: 500, hidden: false),
        TopologySnapshotChestGroup(id: "r/1", roomId: "r", liveDrawerCount: 1, hidden: false),
        TopologySnapshotChestGroup(id: "r/2", roomId: "r", liveDrawerCount: 1, hidden: true)]),
]

@Suite("TopologyContainment")
struct TopologyContainmentTests {
    @Test("wings, rooms and chest groups follow the tree, and each drawer is placed by its parent")
    func placementAndTiers() throws {
        let tree = EstateNodeTree(rootId: "root", nodes: [
            treeNode("w", parent: "root", .wing, live: 4, name: "Orchard"),
            treeNode("r1", parent: "w", .room, live: 3, name: "Alpha"),
            treeNode("c1", parent: "r1", .chest, live: 1, hidden: true, name: "Private chest"),
            treeNode("r2", parent: "w", .room, live: 1, hidden: true),
        ])
        let stamped = Drawer(id: "stamped", content: "stamped", parentNodeId: "c1", addedBy: "test",
                             filedAt: containmentNow, embeddingModelID: "none", tombstonedAt: containmentNow, udcCode: "000")
        let drawers = [
            containmentDrawer("direct", parent: "R1"),
            containmentDrawer("dead-direct", parent: "r1", tombstoned: true),
            stamped,
            containmentDrawer("held", parent: "C1"),
            // State tombstoned with no tombstonedAt: placed in its group, not live there.
            containmentDrawer("gone", parent: "c1", tombstoned: true),
            containmentDrawer("hidden-direct", parent: "r2"),
            containmentDrawer("stray", parent: "nowhere"),
        ]
        let containment = TopologyContainment(tree: tree, drawers: drawers)

        #expect(containment.wings == [
            TopologySnapshotContainer(id: "w", wingId: nil, liveDrawerCount: 3, hidden: false, name: "Orchard")])
        #expect(containment.rooms == [
            TopologySnapshotContainer(id: "r1", wingId: "w", liveDrawerCount: 2, hidden: false, name: "Alpha"),
            TopologySnapshotContainer(id: "r2", wingId: "w", liveDrawerCount: 1, hidden: true, name: nil)])
        #expect(containment.chestGroups == [
            TopologySnapshotChestGroup(id: "r1/0", roomId: "r1", liveDrawerCount: 1, hidden: true)])
        #expect(containment.placements == [
            "direct": .init(roomId: "r1", chestGroupId: nil),
            "dead-direct": .init(roomId: "r1", chestGroupId: nil),
            "stamped": .init(roomId: "r1", chestGroupId: "r1/0"),
            "held": .init(roomId: "r1", chestGroupId: "r1/0"),
            "gone": .init(roomId: "r1", chestGroupId: "r1/0"),
            "hidden-direct": .init(roomId: "r2", chestGroupId: nil),
        ])

        let encoder = JSONEncoder()
        func keys(_ value: some Encodable) throws -> Set<String> {
            let object = try JSONSerialization.jsonObject(with: encoder.encode(value)) as? [String: Any]
            return Set(try #require(object).keys)
        }
        #expect(try keys(containment.wings[0]) == ["id", "liveDrawerCount", "hidden", "name"])
        #expect(try keys(containment.rooms[1]) == ["id", "wingId", "liveDrawerCount", "hidden"])
        #expect(try keys(containment.chestGroups[0]) == ["id", "roomId", "liveDrawerCount", "hidden"])
    }

    @Test("a chest splits into groups of at most 500 in drawer-id order, and the room's next chest follows",
          arguments: splitRows)
    fileprivate func chestSplit(row: SplitRow) {
        let tree = EstateNodeTree(rootId: "root", nodes: [
            treeNode("w", parent: "root", .wing),
            treeNode("r", parent: "w", .room),
            treeNode("big", parent: "r", .chest),
            treeNode("small", parent: "r", .chest, hidden: true),
        ])
        let ids = (0..<row.first).map { String(format: "d-%04d", $0) }
        let drawers = ids.reversed().map { containmentDrawer($0, parent: "big") }
            + [containmentDrawer("lone", parent: "small")]
        let containment = TopologyContainment(tree: tree, drawers: drawers)

        #expect(containment.chestGroups == row.groups)
        if row.first == 501 {
            #expect(containment.placements["d-0499"]?.chestGroupId == "r/0")
            #expect(containment.placements["d-0500"]?.chestGroupId == "r/1")
        }
        #expect(containment.placements["lone"]?.chestGroupId == row.groups.last?.id)
    }
}
