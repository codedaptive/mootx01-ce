import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite("Topology-change signature")
struct TopologyChangeSignatureTests {
    let t0 = Date(timeIntervalSince1970: 1_750_000_000)

    @Test("empty estate signature includes the root node")
    func emptyEstateSignatureIncludesRoot() async throws {
        let (kit, handle) = try await openEstate(owner: "empty")
        let sig = try await kit.topologyChangeSignature(for: handle)
        #expect(sig == "0,0,0,0,0,0,0,0,0,1,0")
        try await kit.close(handle)
    }

    @Test func nodeSequenceChangesSignature() async throws {
        let (kit, handle) = try await openEstate(owner: "node-sequence")
        let estate = try await kit.estate(for: handle)
        let store = await estate.nodeStore
        let root = try #require(try await store.rootNode())
        let wing = try await store.createNode(displayName: "wing", parentId: root.id, now: t0)
        let room = try await store.createNode(displayName: "room", parentId: wing.id, now: t0)
        #expect(try await kit.topologyChangeSignature(for: handle) == "0,0,0,0,0,0,0,0,0,3,0")
        let name = NodeStore.chestName(lowKeyHex: String(repeating: "0", count: 128), hidden: false, ordinal: 0)
        _ = try await store.createChest(roomId: room.id, name: name, now: t0)
        #expect(try await kit.topologyChangeSignature(for: handle) == "0,0,0,0,0,0,0,0,0,4,0")
        _ = try await store.tombstoneNode(id: room.id, now: t0)
        #expect(try await kit.topologyChangeSignature(for: handle) == "0,0,0,0,0,0,0,0,0,4,1")
        try await kit.close(handle)
    }

    @Test func chestRevivalChangesSignature() async throws {
        let (kit, handle) = try await openEstate(owner: "chest-revival")
        let estate = try await kit.estate(for: handle)
        let store = await estate.nodeStore
        let root = try #require(try await store.rootNode())
        let wing = try await store.createNode(displayName: "wing", parentId: root.id, now: t0)
        let room = try await store.createNode(displayName: "room", parentId: wing.id, now: t0)
        let name = NodeStore.chestName(lowKeyHex: String(repeating: "0", count: 128), hidden: false, ordinal: 0)
        let chest = try await store.createChest(roomId: room.id, name: name, now: t0)
        _ = try await store.tombstoneNode(id: chest.id, now: t0)
        #expect(try await kit.topologyChangeSignature(for: handle) == "0,0,0,0,0,0,0,0,0,4,1")
        _ = try await store.createChest(roomId: room.id, name: name, now: t0)
        #expect(try await kit.topologyChangeSignature(for: handle) == "0,0,0,0,0,0,0,0,0,4,0")
        try await kit.close(handle)
    }

    @Test("node write changes the signature", arguments: [
        (TopologySignatureNodeWrite.wing, "0,0,0,0,0,0,0,0,0,3,0", "0,0,0,0,0,0,0,0,0,4,0"),
        (.room, "0,0,0,0,0,0,0,0,0,3,0", "0,0,0,0,0,0,0,0,0,4,0"),
        (.chest, "0,0,0,0,0,0,0,0,0,3,0", "0,0,0,0,0,0,0,0,0,4,0"),
        (.tombstoneRoom, "0,0,0,0,0,0,0,0,0,3,0", "0,0,0,0,0,0,0,0,0,3,1"),
        (.reviveChest, "0,0,0,0,0,0,0,0,0,4,1", "0,0,0,0,0,0,0,0,0,4,0"),
    ])
    func nodeWriteChangesSignature(_ write: TopologySignatureNodeWrite, expectedBefore: String, expectedAfter: String) async throws {
        let (kit, handle) = try await openEstate(owner: "node-write-\(write)")
        let estate = try await kit.estate(for: handle)
        let store = await estate.nodeStore
        let root = try #require(try await store.rootNode())
        let wing = try await store.createNode(displayName: "setup wing", parentId: root.id, now: t0)
        let room = try await store.createNode(displayName: "setup room", parentId: wing.id, now: t0)
        let chestName = NodeStore.chestName(lowKeyHex: String(repeating: "0", count: 128), hidden: false, ordinal: 0)
        if write == .reviveChest {
            let chest = try await store.createChest(roomId: room.id, name: chestName, now: t0)
            _ = try await store.tombstoneNode(id: chest.id, now: t0)
        }

        let before = try await kit.topologyChangeSignature(for: handle)
        switch write {
        case .wing:
            _ = try await store.createNode(displayName: "new wing", parentId: root.id, now: t0)
        case .room:
            _ = try await store.createNode(displayName: "new room", parentId: wing.id, now: t0)
        case .chest, .reviveChest:
            _ = try await store.createChest(roomId: room.id, name: chestName, now: t0)
        case .tombstoneRoom:
            _ = try await store.tombstoneNode(id: room.id, now: t0)
        }
        let after = try await kit.topologyChangeSignature(for: handle)
        #expect(before == expectedBefore)
        #expect(after == expectedAfter)
        try await kit.close(handle)
    }

    @Test("drawer capture advances audit component; tunnel and kgfact stay 0")
    func drawerCaptureAdvancesAuditComponent() async throws {
        let (kit, handle) = try await openEstate(owner: "drawer")
        _ = try await signatureDrawer(kit, handle, text: "alpha")
        #expect(try await kit.topologyChangeSignature(for: handle) == "1,0,0,0,0,0,0,0,0,3,0")
        try await kit.close(handle)
    }

    @Test("unchanged estate has a stable signature")
    func unchangedEstateSignsEqualTwice() async throws {
        let (kit, handle) = try await openEstate(owner: "unchanged")
        let first = try await kit.topologyChangeSignature(for: handle)
        let second = try await kit.topologyChangeSignature(for: handle)
        #expect(first == second)
        try await kit.close(handle)
    }
}
