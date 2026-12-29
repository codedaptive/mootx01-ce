// codechi:test integration
import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

@Suite(.scratchDirectory)
struct LiveContainerCountsTests {
    @Test func liveContainerCountsAcrossContainers() async throws {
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
        let other = try await fixture.capture("other live", room: "other")
        let dead = try await fixture.capture("only tombstoned", room: "dead")
        let oddUpper = try await fixture.capture("non-uuid upper", room: "extra")
        let oddLower = try await fixture.capture("non-uuid lower", room: "extra")
        let mixedCase = try await fixture.capture("mixed-case uuid", room: "extra")
        let mixedKey = "AbCdEf01-2345-6789-aBcD-eF0123456789"
        let otherRoom = other.parentNodeId.uppercased()

        let parents = [room, room.lowercased(), chest, chest, chest]
        for index in drawers.indices {
            var values: [String: TypedValue] = ["parent_node_id": .text(parents[index])]
            if index == 4 { values["tombstonedAt"] = .timestamp(TestInstant.now) }
            try await fixture.update(drawers[index].id, values)
        }
        try await fixture.update(dead.id, ["tombstonedAt": .timestamp(TestInstant.now)])
        try await fixture.update(oddUpper.id, ["parent_node_id": .text("Odd-Key")])
        try await fixture.update(oddLower.id, ["parent_node_id": .text("odd-key")])
        try await fixture.update(mixedCase.id, ["parent_node_id": .text(mixedKey)])

        fixture.log.clear()
        let counts = try await fixture.estate.liveContainerCounts()
        #expect(fixture.log.groupedCalls == ["drawers"])
        #expect(fixture.log.queries.isEmpty)
        #expect(counts == [room: 2, chest: 2, otherRoom: 1, "Odd-Key": 1, "odd-key": 1, mixedKey: 1])
        for (container, count) in counts {
            #expect(try await fixture.estate.liveDrawerCount(containerNodeId: container) == count)
        }
    }

    @Test func liveContainerCountsEmptyEstate() async throws {
        let fixture = try await RoomMembersFixture.make()
        fixture.log.clear()
        #expect(try await fixture.estate.liveContainerCounts().isEmpty)
        #expect(fixture.log.groupedCalls == ["drawers"])
        #expect(fixture.log.queries.isEmpty)
    }
}
