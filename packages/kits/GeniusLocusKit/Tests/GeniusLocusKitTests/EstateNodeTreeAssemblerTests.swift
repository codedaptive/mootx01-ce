// Assembler input contract: Wing(id:name:rooms:), Room(id:name:direct:chests:),
// Chest(id:tally:), Tally(live:visible:); assemble(rootId:wings:) returns EstateNodeTree.
import Testing
@testable import GeniusLocusKit

@Suite("Estate node tree assembler")
struct EstateNodeTreeAssemblerTests {
    typealias A = EstateNodeTreeAssembler

    @Test("preorder, parent ids, subtree sums and visible names")
    func preorderAndSubtreeSums() throws {
        let tree = A.assemble(rootId: "root", wings: [
            .init(id: "w1", name: "Wing one", rooms: [
                .init(id: "r1", name: "Room one", direct: .init(live: 2, visible: 1), chests: [
                    .init(id: "c1", tally: .init(live: 3, visible: 2)),
                    .init(id: "c2", tally: .init(live: 4, visible: 0))]),
                .init(id: "r2", name: "Room two", direct: .init(live: 1, visible: 0), chests: [])]),
            .init(id: "w2", name: "Wing two", rooms: [])])
        #expect(tree.rootId == "root")
        #expect(tree.nodes.map(\.id) == ["w1", "r1", "c1", "c2", "r2", "w2"])
        #expect(tree.nodes.map(\.parentId) == ["root", "w1", "r1", "r1", "w1", "root"])
        #expect(tree.nodes.map(\.depth) == [1, 2, 3, 3, 2, 1])
        #expect(tree.nodes.map(\.kind) == [.wing, .room, .chest, .chest, .room, .wing])
        #expect(tree.nodes.map(\.liveDrawerCount) == [10, 9, 3, 4, 1, 0])
        #expect(tree.nodes.map(\.isHidden) == [false, false, false, true, true, true])
        #expect(tree.nodes.map(\.displayName) == ["Wing one", "Room one", nil, nil, nil, nil])
        let direct = try #require(tree.nodes[1].directDrawers)
        #expect(direct.liveDrawerCount == 2)
        #expect(!direct.isHidden)
        let restricted = try #require(tree.nodes[4].directDrawers)
        #expect(restricted.liveDrawerCount == 1)
        #expect(restricted.isHidden)
        #expect(tree.nodes[0].directDrawers == nil)
        #expect(tree.nodes[2].directDrawers == nil)
    }

    @Test("empty direct group is absent even beside visible chests")
    func emptyDirectGroupIsAbsent() throws {
        let tree = A.assemble(rootId: "root", wings: [
            .init(id: "w", name: "W", rooms: [
                .init(id: "r", name: "R", direct: .init(live: 0, visible: 0), chests: [
                    .init(id: "c", tally: .init(live: 1, visible: 1))])])])
        let room = try #require(tree.nodes.first { $0.id == "r" })
        #expect(room.directDrawers == nil)
        #expect(room.liveDrawerCount == 1)
        #expect(!room.isHidden)
        #expect(room.displayName == "R")
    }

    @Test("direct groups are not capped or split at chest capacity")
    func directGroupReportsSixHundred() throws {
        let tree = A.assemble(rootId: "root", wings: [
            .init(id: "w", name: "W", rooms: [
                .init(id: "r", name: "R", direct: .init(live: 600, visible: 600), chests: [])])])
        #expect(tree.nodes.map(\.liveDrawerCount) == [600, 600])
        let group = try #require(tree.nodes[1].directDrawers)
        #expect(group.liveDrawerCount == 600)
        #expect(!group.isHidden)
        #expect(tree.nodes.count == 2)
    }
}
