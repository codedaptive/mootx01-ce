import Foundation
import Testing
import LocusKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite("Grant scopes over chest-held drawers")
struct GrantScopeChestDisclosureTests {
    private func recall(scope: GrantScope, owner: String) async throws -> (actual: Set<String>, wing: Set<String>, sameRoom: String) {
        let kit = GeniusLocusKit()
        let (_, source) = try await openEstate(owner: "\(owner)-source", kit: kit, federate: true)
        let (_, requester) = try await openEstate(owner: "\(owner)-requester", kit: kit, federate: true)
        let original = try await captureDrawer(kit, source, tag: "chest", room: "R", wing: "W")
        let estate = try await kit.estate(for: source)
        #expect(try await estate.rebinRoom(wing: "W", room: "R", now: Date(timeIntervalSince1970: 1_750_000_000)) == 1)
        let chest = try #require(try await estate.chests(in: "W", room: "R").first)
        #expect(try await estate.drawersIn(containerNodeId: chest.chestNodeId).map(\.id) == [original.id])
        let direct = try await captureDrawer(kit, source, tag: "direct", room: "R", wing: "W", sensitivity: .restricted)
        #expect(direct.parentNodeId.lowercased() == original.parentNodeId.lowercased())
        try await kit.mutate(source, MutateFrame(rowID: direct.id, kind: .correctSensitivity(.normal)), now: Date(timeIntervalSince1970: 1_750_000_000))
        let sameRoom = try await captureDrawer(kit, source, tag: "same-room", room: "R", wing: "W2")
        _ = try await captureDrawer(kit, source, tag: "wing-named-room", room: "W", wing: "W2")
        _ = try await kit.issueGrant(source, GrantOptions(
            granteeEstateID: requester.estateUUID, scope: scope, custodyMode: .handedOver,
            lifetime: .permanent, contentLevel: 0), now: Date(timeIntervalSince1970: 1_750_000_000))
        let result = try await kit.federatedRecall(
            RecallFrame(filterChain: [.unconfirmed]), from: source, requestedBy: requester,
            now: Date(timeIntervalSince1970: 1_750_000_000))
        let actual = Set(result.drawers.map(\.id))
        try await kit.close(source)
        try await kit.close(requester)
        return (actual, [original.id, direct.id], sameRoom.id)
    }

    @Test("wing grant excludes another wing and a room named like the wing")
    func wingGrantDisclosesOnlyThatWing() async throws {
        let result = try await recall(scope: .wing("W"), owner: "grant-wing")
        #expect(result.actual == result.wing)
    }

    @Test("room grant matches the room name in every wing")
    func roomGrantDisclosesSameNamedRoomInOtherWing() async throws {
        let result = try await recall(scope: .room("R"), owner: "grant-room")
        // Swift's room scope matches by room name alone, including W2/R.
        #expect(result.actual == result.wing.union([result.sameRoom]))
    }
}
