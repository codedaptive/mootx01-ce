import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

extension DrawerStoreTests {
    @Test("drawersIn(wing:) returns only matching wing, in event-time order")
    func drawersInWing() async throws {
        // drawersIn(wing:) resolves drawers via the node tree: it finds
        // the wing node by lookup_name, then all room nodes under it, then
        // queries drawers by parent_node_id. Open one storage backend shared
        // by both DrawerStore and NodeStore so the node tree is visible to
        // the drawer query.
        let url = makeTempURL()
        let storage = TestStorage.sqlite(url)
        // DrawerStore.init opens the full LocusKit schema (nodes table included).
        let store = try await DrawerStore(storage: storage, now: TestInstant.now)
        let nodeStore = NodeStore(storage: storage)
        let root = try await nodeStore.createRoot(displayName: "Estate", now: t(0))
        let wingA = try await nodeStore.createNode(displayName: "wing-a", parentId: root.id, now: t(1))
        let wingB = try await nodeStore.createNode(displayName: "wing-b", parentId: root.id, now: t(2))
        let roomUnderA = try await nodeStore.createNode(displayName: "room-a", parentId: wingA.id, now: t(3))
        let roomUnderB = try await nodeStore.createNode(displayName: "room-b", parentId: wingB.id, now: t(4))

        // Construct drawers whose parentNodeId is the room node's UUID string.
        let dA = Drawer(
            id: TestStorage.tid("a"), content: "content-a",
            parentNodeId: roomUnderA.id.uuidString,
            addedBy: "bilby", filedAt: t(2), embeddingModelID: "minilm-v6")
        let dB = Drawer(
            id: TestStorage.tid("b"), content: "content-b",
            parentNodeId: roomUnderA.id.uuidString,
            addedBy: "bilby", filedAt: t(1), embeddingModelID: "minilm-v6")
        let dC = Drawer(
            id: TestStorage.tid("c"), content: "content-c",
            parentNodeId: roomUnderB.id.uuidString,
            addedBy: "bilby", filedAt: t(3), embeddingModelID: "minilm-v6")
        try await store.addDrawer(dA, now: TestInstant.now)
        try await store.addDrawer(dB, now: TestInstant.now)
        try await store.addDrawer(dC, now: TestInstant.now)

        // drawers in wing-a should be dB then dA: event time defaults to filedAt, t(1) then t(2).
        let result = try await store.drawersIn(wing: "wing-a")
        #expect(result.map(\.id) == [TestStorage.tid("b"), TestStorage.tid("a")])
    }

    @Test("drawersIn(wing:room:) returns only matching pair")
    func drawersInWingRoom() async throws {
        // drawersIn(wing:room:) resolves via the node tree: finds the room
        // node under the named wing, then queries drawers by parent_node_id.
        let url = makeTempURL()
        let storage = TestStorage.sqlite(url)
        let store = try await DrawerStore(storage: storage, now: TestInstant.now)
        let nodeStore = NodeStore(storage: storage)
        let root = try await nodeStore.createRoot(displayName: "Estate", now: t(0))
        let wingNode = try await nodeStore.createNode(displayName: "w", parentId: root.id, now: t(1))
        let roomR1 = try await nodeStore.createNode(displayName: "r1", parentId: wingNode.id, now: t(2))
        let roomR2 = try await nodeStore.createNode(displayName: "r2", parentId: wingNode.id, now: t(3))

        let dA = Drawer(
            id: TestStorage.tid("a"), content: "content-a",
            parentNodeId: roomR1.id.uuidString,
            addedBy: "bilby", filedAt: t(1), embeddingModelID: "minilm-v6")
        let dB = Drawer(
            id: TestStorage.tid("b"), content: "content-b",
            parentNodeId: roomR2.id.uuidString,
            addedBy: "bilby", filedAt: t(2), embeddingModelID: "minilm-v6")
        let dC = Drawer(
            id: TestStorage.tid("c"), content: "content-c",
            parentNodeId: roomR1.id.uuidString,
            addedBy: "bilby", filedAt: t(3), embeddingModelID: "minilm-v6")
        try await store.addDrawer(dA, now: TestInstant.now)
        try await store.addDrawer(dB, now: TestInstant.now)
        try await store.addDrawer(dC, now: TestInstant.now)

        // Only drawers in wing "w" / room "r1": dA and dC.
        let result = try await store.drawersIn(wing: "w", room: "r1")
        #expect(Set(result.map(\.id)) == [TestStorage.tid("a"), TestStorage.tid("c")])
    }

    @Test("drawersIn(wing:room:) covers the room's chests, and a chest resolves to its room's names")
    func drawersInWingRoomCoversChests() async throws {
        // ADR-026: a chest is a depth-3 node under a room. A room read is the
        // subtree (drawers on the room itself plus every chest), and a
        // drawer parented to a chest still resolves to (wing, room).
        let url = makeTempURL()
        let storage = TestStorage.sqlite(url)
        let store = try await DrawerStore(storage: storage, now: TestInstant.now)
        let nodeStore = NodeStore(storage: storage)
        let root = try await nodeStore.createRoot(displayName: "Estate", now: t(0))
        let wingNode = try await nodeStore.createNode(displayName: "w", parentId: root.id, now: t(1))
        let roomR1 = try await nodeStore.createNode(displayName: "r1", parentId: wingNode.id, now: t(2))
        let roomR2 = try await nodeStore.createNode(displayName: "r2", parentId: wingNode.id, now: t(3))
        let chest = try await nodeStore.createNode(displayName: "chest-1", parentId: roomR1.id, now: t(4))
        #expect(chest.depth == 3)

        try await store.addDrawer(Drawer(
            id: TestStorage.tid("a"), content: "content-a", parentNodeId: roomR1.id.uuidString,
            addedBy: "bilby", filedAt: t(1), embeddingModelID: "minilm-v6"), now: TestInstant.now)
        try await store.addDrawer(Drawer(
            id: TestStorage.tid("b"), content: "content-b", parentNodeId: chest.id.uuidString,
            addedBy: "bilby", filedAt: t(2), embeddingModelID: "minilm-v6"), now: TestInstant.now)
        try await store.addDrawer(Drawer(
            id: TestStorage.tid("c"), content: "content-c", parentNodeId: roomR2.id.uuidString,
            addedBy: "bilby", filedAt: t(3), embeddingModelID: "minilm-v6"), now: TestInstant.now)

        let result = try await store.drawersIn(wing: "w", room: "r1")
        #expect(result.map(\.id) == [TestStorage.tid("a"), TestStorage.tid("b")],
                "the room read is the subtree, in eventTime order")
        #expect(try await store.chestNodeIds(roomNodeId: roomR1.id.uuidString) == [chest.id.uuidString])

        let names = try await store.resolveNodeNames(parentNodeIds: [chest.id.uuidString, roomR2.id.uuidString])
        #expect(names[chest.id.uuidString]?.wing == "w")
        #expect(names[chest.id.uuidString]?.room == "r1")
        #expect(names[roomR2.id.uuidString]?.room == "r2")
    }

    @Test("drawersBySource(file:) returns only matching source")
    func drawersBySource() async throws {
        let (store, url) = try await makeStore()
        try await store.addDrawer(sampleDrawer(id: TestStorage.tid("a"), sourceFile: "/x.md", chunkIndex: 0), now: TestInstant.now)
        try await store.addDrawer(sampleDrawer(id: TestStorage.tid("b"), sourceFile: "/x.md", chunkIndex: 1), now: TestInstant.now)
        try await store.addDrawer(sampleDrawer(id: TestStorage.tid("c"), sourceFile: "/y.md", chunkIndex: 0), now: TestInstant.now)
        let result = try await store.drawersBySource(file: "/x.md")
        #expect(result.map(\.id) == [TestStorage.tid("a"), TestStorage.tid("b")])
    }

    @Test("allDrawers returns full corpus in event-time order (event time defaults to filedAt)")
    func allDrawersReturned() async throws {
        let (store, url) = try await makeStore()
        try await store.addDrawer(sampleDrawer(id: TestStorage.tid("a"), filedAt: t(3)), now: TestInstant.now)
        try await store.addDrawer(sampleDrawer(id: TestStorage.tid("b"), filedAt: t(1)), now: TestInstant.now)
        try await store.addDrawer(sampleDrawer(id: TestStorage.tid("c"), filedAt: t(2)), now: TestInstant.now)
        let result = try await store.allDrawers()
        #expect(result.map(\.id) == [TestStorage.tid("b"), TestStorage.tid("c"), TestStorage.tid("a")])
    }
}
