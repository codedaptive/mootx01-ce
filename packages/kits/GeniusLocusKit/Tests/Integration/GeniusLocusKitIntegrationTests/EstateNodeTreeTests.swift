import Foundation
import Testing
import LocusKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite("Estate node tree")
struct EstateNodeTreeTests {
    @Test("tree preserves lookup order, depths, parents and counts")
    func treeShapeAndOrder() async throws {
        let (kit, handle) = try await openEstate(owner: "tree-shape")
        _ = try await captureDrawer(kit, handle, tag: "z", room: "Zulu", wing: "Tree wing")
        _ = try await captureDrawer(kit, handle, tag: "a", room: "Alpha", wing: "Tree wing")
        let tree = try await kit.estateNodeTree(in: handle)
        let wing = try #require(tree.nodes.first { $0.displayName == "Tree wing" })
        let alpha = try #require(tree.nodes.first { $0.displayName == "Alpha" })
        let zulu = try #require(tree.nodes.first { $0.displayName == "Zulu" })
        #expect(wing.kind == .wing)
        #expect(wing.depth == 1)
        #expect(wing.parentId == tree.rootId)
        #expect(wing.liveDrawerCount == 2)
        #expect(alpha.kind == .room && alpha.depth == 2 && alpha.parentId == wing.id)
        #expect(zulu.kind == .room && zulu.depth == 2 && zulu.parentId == wing.id)
        #expect(alpha.liveDrawerCount == 1 && zulu.liveDrawerCount == 1)
        #expect(tree.nodes.filter { $0.parentId == wing.id }.map(\.displayName) == ["Alpha", "Zulu"])
        for id in [tree.rootId, wing.id, alpha.id, zulu.id] {
            #expect(UUID(uuidString: id) != nil)
            #expect(id == id.lowercased())
        }
        try await kit.close(handle)
    }

    @Test("restricted room is hidden while its wing remains visible")
    func hiddenRoomDoesNotHideVisibleWing() async throws {
        let (kit, handle) = try await openEstate(owner: "tree-hidden")
        _ = try await captureDrawer(kit, handle, tag: "visible", room: "Visible", wing: "Mixed")
        let restricted = try await captureDrawer(
            kit, handle, tag: "restricted", room: "Restricted", wing: "Mixed", sensitivity: .restricted)
        let estate = try await kit.estate(for: handle)
        let root = try #require(try await estate.nodeStore.rootNode())
        let empty = try await estate.nodeStore.createNode(
            displayName: "Empty Wing", parentId: root.id, now: Date(timeIntervalSince1970: 1_750_000_000))
        let tree = try await kit.estateNodeTree(in: handle)
        let room = try #require(tree.nodes.first { $0.id == restricted.parentNodeId.lowercased() })
        let wing = try #require(tree.nodes.first { $0.id == room.parentId })
        #expect(room.liveDrawerCount == 1)
        #expect(room.isHidden)
        #expect(room.displayName == nil)
        #expect(!wing.isHidden)
        #expect(wing.displayName == "Mixed")
        #expect(wing.liveDrawerCount == 2)
        let emptyWing = try #require(tree.nodes.first { $0.id == empty.id.uuidString.lowercased() })
        #expect(emptyWing.isHidden)
        #expect(emptyWing.displayName == nil)
        try await kit.close(handle)
    }

    @Test("chest names are absent and direct drawers remain a separate group")
    func rebinnedChestAndDirectGroup() async throws {
        let (kit, handle) = try await openEstate(owner: "tree-chest")
        _ = try await captureDrawer(kit, handle, tag: "visible", room: "Rebinned", wing: "W")
        let estate = try await kit.estate(for: handle)
        #expect(try await estate.rebinRoom(wing: "W", room: "Rebinned", now: Date(timeIntervalSince1970: 1_750_000_000)) == 1)
        _ = try await captureDrawer(kit, handle, tag: "private", room: "Rebinned", wing: "W", sensitivity: .restricted)
        let tree = try await kit.estateNodeTree(in: handle)
        let room = try #require(tree.nodes.first { $0.displayName == "Rebinned" })
        let chest = try #require(tree.nodes.first { $0.parentId == room.id && $0.kind == .chest })
        #expect(chest.depth == 3)
        #expect(chest.liveDrawerCount == 1)
        #expect(!chest.isHidden)
        #expect(chest.displayName == nil)
        #expect(room.liveDrawerCount == 2)
        let direct = try #require(room.directDrawers)
        #expect(direct.liveDrawerCount == 1)
        #expect(direct.isHidden)
        try await kit.close(handle)
    }

    @Test("stale handle throws estateNotOpen")
    func staleHandleThrowsEstateNotOpen() async throws {
        let (kit, handle) = try await openEstate(owner: "tree-stale")
        try await kit.close(handle)
        let error = await #expect(throws: GeniusLocusKitError.self) {
            try await kit.estateNodeTree(in: handle)
        }
        if case .estateNotOpen(let id)? = error {
            #expect(id == handle.estateUUID)
        } else {
            Issue.record("expected estateNotOpen")
        }
    }
}
