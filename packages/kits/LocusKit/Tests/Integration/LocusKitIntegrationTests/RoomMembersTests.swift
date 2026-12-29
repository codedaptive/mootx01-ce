// codechi:test integration
import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

@Suite(.scratchDirectory)
struct RoomMembersTests {
    @Test func roomMembersProjectionAndMembership() async throws {
        let fixture = try await RoomMembersFixture.make()
        var drawers: [Drawer] = []
        for index in 0..<5 {
            drawers.append(try await fixture.capture(
                "\(index)" + String(repeating: "large content ", count: 4096),
                now: TestInstant.now.addingTimeInterval(TimeInterval(5 - index))))
        }
        let room = drawers[0].parentNodeId.uppercased()
        #expect(try await fixture.estate.rebinRoom(wing: "w", room: "study", now: TestInstant.now.addingTimeInterval(10)) == 1)
        let chest = try #require(try await fixture.estate.chests(in: "w", room: "study").first).chestNodeId.uppercased()
        let ids = [
            "B0000000-0000-4000-8000-000000000001",
            "a0000000-0000-4000-8000-000000000001",
            "A0000000-0000-4000-8000-000000000001",
            "b0000000-0000-4000-8000-000000000001",
            "C0000000-0000-4000-8000-000000000001",
        ]
        let parents = [room, chest.lowercased(), room.lowercased(), chest, chest]
        let bitmaps: [Int64] = [0, 1048576 + (3 << 12) + 49 * 64 + 33, (3 << 12) + 1027, 1048576 + 48 * 64 + 2, 0]
        for index in drawers.indices {
            var values: [String: TypedValue] = [
                "id": .text(ids[index]), "parent_node_id": .text(parents[index]),
                "adjectiveBitmap": .bitmap(bitmaps[index]),
            ]
            if index == 4 { values["tombstonedAt"] = .timestamp(TestInstant.now) }
            try await fixture.update(drawers[index].id, values)
        }
        fixture.log.clear()
        let members = try await fixture.estate.roomMembers(wing: "w", room: "study")
        #expect(members == [
            RoomMember(drawerId: ids[2], chestId: room, state: 3, tier: 16),
            RoomMember(drawerId: ids[1], chestId: chest, state: 33, tier: 49),
            RoomMember(drawerId: ids[0], chestId: room, state: 0, tier: 0),
            RoomMember(drawerId: ids[3], chestId: chest, state: 2, tier: 48),
        ])
        let queries = fixture.log.queries
        #expect(!queries.isEmpty)
        for query in queries {
            #expect(query.columns?.count == 3)
            #expect(Set(query.columns ?? []) == Set(["id", "parent_node_id", "adjectiveBitmap"]))
            #expect(!query.order.contains("content"))
        }
    }

    @Test func roomMembersSkipsCorruptLiveRow() async throws {
        let fixture = try await RoomMembersFixture.make()
        let ids = [
            "00000000-0000-0000-0000-00000000000A",
            "00000000-0000-0000-0000-00000000000a",
            "00000000-0000-0000-0000-00000000000b",
            "00000000-0000-0000-0000-00000000000C",
            "00000000-0000-0000-0000-00000000000d",
        ]
        for index in ids.indices {
            let drawer = try await fixture.capture("member \(index)")
            try await fixture.update(drawer.id, ["id": .text(ids[index])])
        }
        var warnings: [String] = []
        let clean = try await fixture.estate.roomMembers(wing: "w", room: "study") { warnings.append($0) }
        #expect(clean.map(\.drawerId) == ids)
        #expect(warnings.isEmpty)

        let room = try #require(clean.first.flatMap { UUID(uuidString: $0.chestId) })
        let nodes = await fixture.estate.nodeStore
        var bindings = 0
        while bindings < InList.chunkSize {
            let chest = try await nodes.createChest(roomId: room, name: String(format: "%0128lx", bindings), now: TestInstant.now)
            bindings += LocusID.spellings(chest.id).count
        }
        let last = try await nodes.createChest(roomId: room, name: String(repeating: "f", count: 128), now: TestInstant.now)
        try await fixture.update(ids[1], ["adjectiveBitmap": .text("invalid-bitmap")])
        try await fixture.update(ids[4], ["adjectiveBitmap": .text("invalid-bitmap"), "parent_node_id": .text(last.id.uuidString)])
        try await fixture.update(ids[2], ["adjectiveBitmap": .text("invalid-bitmap")])
        fixture.log.clear()
        let members = try await fixture.estate.roomMembers(wing: "w", room: "study") { warnings.append($0) }
        #expect(members.map(\.drawerId) == [ids[0], ids[3]])
        #expect(fixture.log.queries.map(\.skipped).sorted() == [1, 2])
        try #require(warnings.count == 1)
        #expect(warnings[0].split(whereSeparator: { !$0.isNumber }).contains("3"))
    }

    @Test(arguments: [("w", "study"), ("w", "missing"), ("missing", "study")])
    func roomMembersEmptyOrAbsent(wing: String, room: String) async throws {
        let fixture = try await RoomMembersFixture.make()
        let drawer = try await fixture.capture("room exists")
        try await fixture.update(drawer.id, ["tombstonedAt": .timestamp(TestInstant.now)])
        #expect(try await fixture.estate.roomMembers(wing: wing, room: room) == [])
    }
}
