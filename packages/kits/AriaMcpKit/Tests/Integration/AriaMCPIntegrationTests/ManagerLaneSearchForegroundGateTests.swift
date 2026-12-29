import Foundation
import GeniusLocusKit
import ServingLib
import Testing
@testable import AriaMCP

@Suite struct ManagerLaneSearchForegroundGateTests {
    @Test func managerLaneSearchLeavesForegroundGate() async throws {
        let fixture = try await makeFirstPartyReviewerFixture()
        let lane = try await firstPartyManagerLane(fixture)
        let gate = fixture.session.kit.foregroundGate
        let before = Date()
        let response = try #require(await lane.handle(JSONRPCRequest(id: .integer(1), method: "tools/call", params: .object([
            "name": .string("moot_memory_search"),
            "arguments": .object(["query": .string("source")]),
            "first_party_provider": FirstPartyInProcessProvider.compatibility,
        ]))))
        let after = Date()
        guard case .result(let result) = response.payload else {
            Issue.record("search did not return a result")
            return
        }
        #expect(result.objectValue?["isError"] == .bool(false))
        #expect(!gate.isBusy)
        let leftAt = try #require(gate.lastLeftAt)
        #expect(leftAt >= before && leftAt <= after)
    }
}
