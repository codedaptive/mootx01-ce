// WingReadsPastBindLimitTests.swift
//
// A wing's subtree is its rooms plus the chests under them, and a wing read
// names every one of them. These tests give a wing 901 rooms (more than
// InList.chunkSize = 900) so the reads cross a chunk boundary; the results
// must equal what one statement would give, in the room read's order
// (eventTime, then content, then id).

import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

@Suite("WingReadsPastBindLimit", .scratchDirectory)
struct WingReadsPastBindLimitTests {

    private static let roomCount = 901

    private func t(_ epoch: TimeInterval) -> Date { Date(timeIntervalSince1970: epoch) }

    /// A wing with `roomCount` rooms, one drawer each. Drawer `i` has event
    /// time `1_700_000_000 + (roomCount - i)`, so the order a read must
    /// produce is the reverse of the filing order.
    private func seededStore() async throws -> (DrawerStore, URL, [String]) {
        let url = TestScratch.directory
            .appendingPathComponent("locuskit-wing-bind-\(UUID().uuidString).sqlite")
        let storage = TestStorage.sqlite(url)
        let store = try await DrawerStore(storage: storage, now: TestInstant.now)
        let nodeStore = NodeStore(storage: storage)
        let root = try await nodeStore.createRoot(displayName: "Estate", now: t(0))
        let wing = try await nodeStore.createNode(displayName: "big", parentId: root.id, now: t(1))
        var parents: [String] = []
        var drawers: [Drawer] = []
        for i in 0..<Self.roomCount {
            let room = try await nodeStore.createNode(
                displayName: String(format: "room-%04d", i), parentId: wing.id, now: t(2))
            parents.append(room.id.uuidString)
            drawers.append(Drawer(
                id: TestStorage.tid("many-\(i)"), content: "content-\(i)",
                parentNodeId: room.id.uuidString, addedBy: "bilby",
                filedAt: t(1_700_000_000),
                eventTime: t(1_700_000_000 + Double(Self.roomCount - i)),
                embeddingModelID: "minilm-v6"))
        }
        // The assertions exercise reads, so capture all fixture drawers in one
        // source transaction rather than committing once per room.
        try await store.insertCaptureBatch(drawers, now: t(1_700_000_000))
        return (store, url, parents)
    }

    // slow: 901 rooms must be created through NodeStore to cross the 900-parent bind chunk.
    @Test("drawersIn(wing:) merges every chunk in event-time order")
    func drawersInWingMergesChunks() async throws {
        let (store, url, _) = try await seededStore()
        defer { try? FileManager.default.removeItem(at: url) }
        let drawers = try await store.drawersIn(wing: "big")
        let expected = (0..<Self.roomCount).reversed().map { TestStorage.tid("many-\($0)") }
        #expect(drawers.map(\.id) == expected)
    }

    // slow: 901 rooms must be created through NodeStore to cross the 900-parent bind chunk.
    @Test("listWings counts every room's drawers")
    func listWingsCountsEveryRoom() async throws {
        let (store, url, _) = try await seededStore()
        defer { try? FileManager.default.removeItem(at: url) }
        let wings = try await store.listWings()
        #expect(wings.count == 1)
        #expect(wings[0].roomCount == Self.roomCount)
        #expect(wings[0].drawerCount == Self.roomCount)
    }

    // slow: 901 rooms must be created through NodeStore to cross the 900-parent bind chunk.
    @Test("resolveNodeNames resolves every parent past one statement")
    func resolveNodeNamesResolvesEveryParent() async throws {
        let (store, url, parents) = try await seededStore()
        defer { try? FileManager.default.removeItem(at: url) }
        let names = try await store.resolveNodeNames(parentNodeIds: parents)
        #expect(names.count == Self.roomCount)
        #expect(names.values.allSatisfy { $0.wing == "big" })
    }
}
