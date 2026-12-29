// Unaudited node writes invalidate the topology snapshot watermark.
import Foundation
import Testing
import GeniusLocusKit
import LocusKit

@Suite("TopologySnapshotNodeWrite")
struct TopologySnapshotNodeWriteTests {
    enum Write {
        case wing, room, chest, tombstoneRoom
    }

    @Test("node writes recompute snapshots", arguments: [
        Write.wing,
        .room,
        .chest,
        .tombstoneRoom,
    ])
    func nodeWriteRecomputes(_ write: Write) async throws {
        try await withWarmSharedEstateLock {
            let fixture = try await SnapshotEstate.make()
            let log = SnapshotLog()
            try await fixture.snapshot(log)
            #expect(await log.records.count == 1)
            let fingerprint = try #require(await log.records.first?.1)
            try await fixture.snapshot(log, previous: fingerprint)
            #expect(await log.records.count == 1)

            let tree = try await fixture.kit.estateNodeTree(in: fixture.handle)
            let roomID = fixture.drawers[1].parentNodeId.lowercased()
            let wingID = try #require(tree.nodes.first { $0.id == roomID }?.parentId)
            let room = try #require(UUID(uuidString: roomID))
            let wing = try #require(UUID(uuidString: wingID))
            let store = await fixture.estate.nodeStore
            let before = try await fixture.kit.topologyChangeSignature(for: fixture.handle)
            switch write {
            case .wing:
                let root = try #require(try await store.rootNode())
                _ = try await store.createNode(displayName: "New wing", parentId: root.id, now: fixture.now)
            case .room:
                _ = try await store.createNode(displayName: "New room", parentId: wing, now: fixture.now)
            case .chest:
                let name = NodeStore.chestName(lowKeyHex: String(repeating: "0", count: 128), hidden: false, ordinal: 0)
                _ = try await store.createChest(roomId: room, name: name, now: fixture.now)
            case .tombstoneRoom:
                _ = try await store.tombstoneNode(id: room, now: fixture.now)
            }
            let after = try await fixture.kit.topologyChangeSignature(for: fixture.handle)
            #expect(after != before)

            try await fixture.snapshot(log, previous: fingerprint)
            let records = await log.records
            #expect(records.count == 2)
            #expect(try #require(records.last?.1) != fingerprint)
            try await fixture.kit.close(fixture.handle)
        }
    }
}
