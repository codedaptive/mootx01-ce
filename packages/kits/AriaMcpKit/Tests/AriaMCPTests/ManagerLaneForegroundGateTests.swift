import Foundation
import GeniusLocusKit
import ServingLib
import Testing
@testable import AriaMCP

@Suite struct ManagerLaneForegroundGateTests {
    @Test(arguments: [("moot_community_probe", true), ("moot_dream", false)])
    func managerLaneHoldsForegroundGate(name: String, enters: Bool) async throws {
        let gate = ForegroundGate()
        let log = ManagerGateLog()
        let identity = FirstPartyServerIdentity(
            name: "ARIA_MCP", binaryVersion: "test", instanceIdentifier: UUID(), estateIdentifier: UUID(),
            descriptorGeneration: 1, credentialGeneration: 1, contractRevision: 2, mcpProtocolVersion: "2025-11-25")
        let lane = ARIA_MCPDispatcher(
            info: .init(name: "test", version: "test"),
            communityHandler: ManagerGateCommunityHandler(gate: gate, log: log)
        ).managerLane(FirstPartyManagerLaneCapability(identity: identity), foregroundGate: gate)
        let before = Date()
        let response = try #require(await lane.handle(JSONRPCRequest(id: .integer(1), method: "tools/call", params: .object([
            "name": .string(name), "arguments": .object([:]),
        ]))))
        let after = Date()
        #expect(!gate.isBusy)
        if enters {
            guard case .result = response.payload else {
                Issue.record("community call did not return a result")
                return
            }
            #expect(await log.observations == [true])
            let leftAt = try #require(gate.lastLeftAt)
            #expect(leftAt >= before && leftAt <= after)
        } else {
            #expect(await log.observations.isEmpty)
            #expect(gate.lastLeftAt == nil)
        }
    }

    @Test func managerLaneKeepsTheGateItWasGiven() {
        let gate = ForegroundGate()
        let identity = FirstPartyServerIdentity(
            name: "ARIA_MCP", binaryVersion: "test", instanceIdentifier: UUID(), estateIdentifier: UUID(),
            descriptorGeneration: 1, credentialGeneration: 1, contractRevision: 2, mcpProtocolVersion: "2025-11-25")
        let lane = ARIA_MCPDispatcher(
            info: .init(name: "test", version: "test"),
            communityHandler: ManagerGateCommunityHandler(gate: gate, log: ManagerGateLog())
        ).managerLane(FirstPartyManagerLaneCapability(identity: identity), foregroundGate: gate)
        #expect(lane.foregroundGate === gate)
    }
}
