import Foundation
import Testing
import LocusKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite("Chest node name resolution")
struct GLKResolveNodeNamesChestTests {
    @Test("chest resolves to its wing and room")
    func chestResolvesToWingAndRoom() async throws {
        let (kit, handle) = try await openEstate(owner: "chest-resolution")
        _ = try await captureDrawer(kit, handle, tag: "chest", room: "Resolution room")
        let estate = try await kit.estate(for: handle)
        let now = Date(timeIntervalSince1970: 1_750_000_000)
        #expect(try await estate.rebinRoom(wing: defaultWingName, room: "Resolution room", now: now) == 1)
        let chest = try #require(try await estate.chests(in: defaultWingName, room: "Resolution room").first)
        let names = try await kit.resolveNodeNames(handle, parentNodeIds: [chest.chestNodeId])
        let resolved = try #require(names[chest.chestNodeId])
        #expect(resolved.wing == defaultWingName)
        #expect(resolved.room == "Resolution room")
        try await kit.close(handle)
    }
}
