import Foundation
import GeniusLocusKit
import ServingLib
@testable import AriaMCP

func managerLaneDispatcher(communityHandler: any CommunityToolHandler) -> ARIA_MCPDispatcher {
    let identity = FirstPartyServerIdentity(
        name: "ARIA_MCP", binaryVersion: "test", instanceIdentifier: UUID(), estateIdentifier: UUID(),
        descriptorGeneration: 1, credentialGeneration: 1, contractRevision: 2, mcpProtocolVersion: "2025-11-25")
    return ARIA_MCPDispatcher(
        info: .init(name: "test", version: "test"), communityHandler: communityHandler
    ).managerLane(FirstPartyManagerLaneCapability(identity: identity), foregroundGate: ForegroundGate())
}

func nestedArrays(levels: Int, leaf: JSONValue = .null) -> JSONValue {
    var value = leaf
    for _ in 0..<levels {
        value = .array([value])
    }
    return value
}

struct DeepCommunityHandler: CommunityToolHandler {
    func isCommunityTool(_ name: String) -> Bool { name == "moot_community_probe" }
    var communityToolList: [ProjectedTool] {
        [
            ProjectedTool(
                name: "moot_community_deep", description: "deep", inputSchema: nestedArrays(levels: 130, leaf: .string("inputSchema")),
                provenance: .community, outputSchema: nestedArrays(levels: 130, leaf: .string("outputSchema")),
                annotations: nestedArrays(levels: 130, leaf: .string("annotations"))),
            ProjectedTool(
                name: "moot_community_probe", description: "probe", inputSchema: .object([:]),
                provenance: .community),
        ]
    }
    func dispatch(name: String, arguments: JSONValue, recallPolicy: FirstPartyRecallPolicy) async throws -> JSONValue {
        nestedArrays(levels: 130)
    }
}

actor ManagerGateLog {
    private(set) var observations: [Bool] = []
    func record(_ busy: Bool) { observations.append(busy) }
}

struct ManagerGateCommunityHandler: CommunityToolHandler {
    let gate: ForegroundGate
    let log: ManagerGateLog
    func isCommunityTool(_ name: String) -> Bool { name == "moot_community_probe" }
    var communityToolList: [ProjectedTool] { [] }
    func dispatch(name: String, arguments: JSONValue, recallPolicy: FirstPartyRecallPolicy) async throws -> JSONValue {
        await log.record(gate.isBusy)
        return .object([:])
    }
}

struct PingCommunityHandler: CommunityToolHandler {
    func isCommunityTool(_ name: String) -> Bool { false }
    var communityToolList: [ProjectedTool] { [] }
    func dispatch(name: String, arguments: JSONValue, recallPolicy: FirstPartyRecallPolicy) async throws -> JSONValue {
        .null
    }
}
