// RoomReadTieBreakTests.swift
//
// The room read orders by eventTime, then content, then id (LOCUSKIT_SPEC
// 3.21.0), with ids compared case-insensitively. Three drawers tie on eventTime
// and content and differ only by id, filed in an order that is neither id order
// nor its reverse. Ids mix case, as rows written by the Swift and Rust ports do,
// so stored-byte order (0a, C0, a0) differs from case-insensitive order
// (0a, a0, C0). A fourth drawer happened one second earlier than the rest, so
// eventTime, not saved time, leads. Two more drawers carry the NFC and NFD
// spellings of one word. Swift String equality calls them equal, but content
// sorts by UTF-8 bytes, so the NFD row (0x65 before 0xC3) comes first. Both sort
// before the "tied room read row" rows: their content starts with c (0x63), and
// t (0x74) comes after it. The room, wing and container reads must all return
// ff, 0c, 0b, 0a, a0, C0, the same sequence the Rust port reads.

import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

@Suite("RoomReadTieBreak", .serialized, .scratchDirectory)
struct RoomReadTieBreakTests {

    /// Filing order, stored exactly as written. The first three tie on event
    /// time and content; the fourth happened one second earlier; the fifth
    /// (NFC) and sixth (NFD) tie on event time with Unicode-equivalent content.
    private static let filed = [
        "C0000000-0000-4000-8000-000000000001",
        "0a000000-0000-4000-8000-000000000002",
        "a0000000-0000-4000-8000-000000000003",
        "ff000000-0000-4000-8000-000000000004",
        "0b000000-0000-4000-8000-000000000005",
        "0c000000-0000-4000-8000-000000000006",
    ]
    private static let content = [
        "tied room read row", "tied room read row", "tied room read row", "tied room read row",
        "caf\u{e9}", "cafe\u{301}",
    ]
    private static let readOrder = [filed[3], filed[5], filed[4], filed[1], filed[2], filed[0]]

    private func t(_ epoch: TimeInterval) -> Date { Date(timeIntervalSince1970: epoch) }

    @Test("rows tied on eventTime come back by content bytes, then case-insensitive id, from the room, wing and container reads")
    func tiedRowsReadInIDOrder() async throws {
        let url = TestScratch.directory
            .appendingPathComponent("locuskit-room-tie-\(UUID().uuidString).sqlite")
        defer { try? FileManager.default.removeItem(at: url) }
        let storage = TestStorage.sqlite(url)
        let store = try await DrawerStore(storage: storage, now: TestInstant.now)
        let nodeStore = NodeStore(storage: storage)
        let root = try await nodeStore.createRoot(displayName: "Estate", now: t(0))
        let wing = try await nodeStore.createNode(displayName: "Tie Wing", parentId: root.id, now: t(1))
        let room = try await nodeStore.createNode(displayName: "Tie Room", parentId: wing.id, now: t(2))
        for (i, id) in Self.filed.enumerated() {
            try await store.addDrawer(Drawer(
                id: id, content: Self.content[i],
                parentNodeId: room.id.uuidString, addedBy: "bilby",
                filedAt: t(1_700_000_000 + Double(i)),
                eventTime: t(i == 3 ? 1_699_999_999 : 1_700_000_000),
                embeddingModelID: "minilm-v6"), now: TestInstant.now)
        }

        let roomRead = try await store.drawersIn(wing: "Tie Wing", room: "Tie Room")
        #expect(roomRead.map { $0.id.lowercased() } == Self.readOrder.map { $0.lowercased() })
        // The store kept both spellings as written, so the fixture really
        // separates byte order from case-insensitive order.
        #expect(roomRead.map(\.id) == Self.readOrder)
        let containerRead = try await store.drawersIn(parentNodeId: room.id.uuidString)
        #expect(containerRead.map(\.id) == Self.readOrder)
        let wingRead = try await store.drawersIn(wing: "Tie Wing")
        #expect(wingRead.map(\.id) == Self.readOrder)
    }
}
