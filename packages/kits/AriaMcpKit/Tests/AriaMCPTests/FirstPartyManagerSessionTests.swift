import Foundation
import GeniusLocusKit
import ServingLib
import Testing
@testable import AriaMCP

private struct ManagerFixedAuthority: FirstPartyRecallPolicyAuthority {
    let policy: FirstPartyRecallPolicy

    func currentFirstPartyRecallPolicy(for caller: FirstPartyProviderCallContext) async -> FirstPartyRecallPolicy {
        policy
    }
}

private actor ManagerPolicyLog {
    private(set) var policies: [FirstPartyRecallPolicy] = []
    func record(_ policy: FirstPartyRecallPolicy) { policies.append(policy) }
}

private struct ManagerCommunityHandler: CommunityToolHandler {
    let log: ManagerPolicyLog
    func isCommunityTool(_ name: String) -> Bool { name == "moot_community_test" }
    var communityToolList: [ProjectedTool] { [] }
    func dispatch(name: String, arguments: JSONValue, recallPolicy: FirstPartyRecallPolicy) async throws -> JSONValue {
        await log.record(recallPolicy)
        return .object([:])
    }
}

private actor ManagerRecordingProvider: FirstPartyProvider {
    private(set) var contexts: [FirstPartyProviderCallContext] = []
    func isFirstPartyProviderTool(_ name: String) async -> Bool { name == "moot_memory_get" }
    var firstPartyProviderToolList: [ProjectedTool] { get async { [] } }
    func dispatchFirstPartyProviderTool(
        name: String, arguments: JSONValue, context: FirstPartyProviderCallContext
    ) async throws -> JSONValue {
        contexts.append(context)
        return .object([:])
    }
}

private actor ManagerFirstPartyHandler: FirstPartyToolHandler {
    func isFirstPartyTool(_ name: String) async -> Bool { name == "first_party.test" }
    var firstPartyToolList: [ProjectedTool] { get async { [] } }
    func dispatch(name: String, arguments: JSONValue) async throws -> JSONValue { .object([:]) }
}

@Suite struct FirstPartyManagerSessionTests {
    private func identity() -> FirstPartyServerIdentity {
        FirstPartyServerIdentity(
            name: "ARIA_MCP", binaryVersion: "test", instanceIdentifier: UUID(), estateIdentifier: UUID(),
            descriptorGeneration: 1, credentialGeneration: 1, contractRevision: 2, mcpProtocolVersion: "2025-11-25")
    }

    private func communityCall() -> JSONRPCRequest {
        JSONRPCRequest(id: .integer(1), method: "tools/call", params: .object([
            "name": .string("moot_community_test"), "arguments": .object([:]),
        ]))
    }

    @Test func managerCommunityPolicyCannotRiseAndCanBeNarrowed() async throws {
        let vectors: [(FirstPartyRecallPolicy, FirstPartyRecallPolicy)] = [
            (.init(maximumSensitivity: .secret, exportability: .any),
             .init(maximumSensitivity: .elevated, exportability: .any)),
            (.init(maximumSensitivity: .normal, exportability: .any),
             .init(maximumSensitivity: .normal, exportability: .any)),
            (.init(maximumSensitivity: .secret, exportability: .exportableOnly),
             .init(maximumSensitivity: .elevated, exportability: .exportableOnly)),
        ]
        for (authority, expected) in vectors {
            let log = ManagerPolicyLog()
            let lane = ARIA_MCPDispatcher(
                info: .init(name: "test", version: "test"), communityHandler: ManagerCommunityHandler(log: log),
                communityRecallPolicyAuthority: ManagerFixedAuthority(policy: authority)
            ).managerLane(FirstPartyManagerLaneCapability(identity: identity()), foregroundGate: ForegroundGate())
            _ = try #require(await lane.handle(communityCall()))
            #expect(await log.policies == [expected])
        }
    }

    @Test func managerProviderPolicyCannotRise() async throws {
        let log = ManagerPolicyLog()
        let provider = ManagerRecordingProvider()
        let lane = ARIA_MCPDispatcher(
            info: .init(name: "test", version: "test"), communityHandler: ManagerCommunityHandler(log: log),
            firstPartyProvider: provider,
            firstPartyRecallPolicyAuthority: ManagerFixedAuthority(
                policy: .init(maximumSensitivity: .secret, exportability: .any))
        ).managerLane(FirstPartyManagerLaneCapability(identity: identity()), foregroundGate: ForegroundGate())
        _ = try #require(await lane.handle(JSONRPCRequest(id: .integer(1), method: "tools/call", params: .object([
            "name": .string("moot_memory_get"), "arguments": .object([:]),
            "first_party_provider": FirstPartyInProcessProvider.compatibility,
        ]))))
        #expect(await provider.contexts.map(\.recallPolicy) == [
            FirstPartyRecallPolicy(maximumSensitivity: .elevated, exportability: .any),
        ])
    }

    @Test func ownerSessionStillReceivesSecretAuthority() async throws {
        let identity = identity()
        let owner = FirstPartyProviderCallContext(
            ownerSessionIdentifier: Array(repeating: 7, count: 16),
            instanceIdentifier: identity.instanceIdentifier, estateIdentifier: identity.estateIdentifier)
        let authority = ManagerFixedAuthority(policy: .init(maximumSensitivity: .secret, exportability: .any))
        let provider = ManagerRecordingProvider()
        _ = try await FirstPartyProviderAdmission.dispatch(
            name: "moot_memory_get", arguments: .object([:]), compatibility: FirstPartyInProcessProvider.compatibility,
            verifiedContext: owner, provider: provider, recallPolicyAuthority: authority)
        #expect(await provider.contexts.map(\.recallPolicy) == [
            FirstPartyRecallPolicy(maximumSensitivity: .secret, exportability: .any),
        ])

        let log = ManagerPolicyLog()
        let lane = ARIA_MCPDispatcher(
            info: .init(name: "test", version: "test"), communityHandler: ManagerCommunityHandler(log: log),
            communityRecallPolicyAuthority: authority
        ).withVerifiedFirstPartyRequest(FirstPartyAuthenticatedRequest(
            sessionIdentifier: owner.sessionIdentifier, sequence: 1, body: Data(), restrictsRecallToExportable: false
        ), identity: identity)
        _ = try #require(await lane.handle(communityCall()))
        #expect(await log.policies == [FirstPartyRecallPolicy(maximumSensitivity: .secret, exportability: .any)])
    }

    @Test func managerSessionMintsFreshIdentityAndNoGrantPolicy() {
        let identity = identity()
        let first = FirstPartyProviderCallContext.managerSession(identity: identity)
        let second = FirstPartyProviderCallContext.managerSession(identity: identity)
        #expect(first.instanceIdentifier == identity.instanceIdentifier)
        #expect(first.estateIdentifier == identity.estateIdentifier)
        #expect(first.sequence == 0)
        #expect(first.recallPolicy == FirstPartyRecallPolicy(maximumSensitivity: .elevated, exportability: .any))
        #expect(first.sessionIdentifier.count == 16)
        #expect(second.sessionIdentifier.count == 16)
        #expect(first.sessionIdentifier != second.sessionIdentifier)
    }

    @Test func managerLaneAnswersPingButStripsFirstPartyHandler() async throws {
        let lane = ARIA_MCPDispatcher(
            info: .init(name: "test", version: "test"), communityHandler: ManagerCommunityHandler(log: ManagerPolicyLog()),
            firstPartyHandler: ManagerFirstPartyHandler()
        ).managerLane(FirstPartyManagerLaneCapability(identity: identity()), foregroundGate: ForegroundGate())
        let ping = try #require(await lane.handle(JSONRPCRequest(id: .integer(1), method: "ping", params: nil)))
        guard case .result(let result) = ping.payload else {
            Issue.record("ping did not return a result")
            return
        }
        #expect(result == .object([:]))
        let call = try #require(await lane.handle(JSONRPCRequest(id: .integer(2), method: "tools/call", params: .object([
            "name": .string("first_party.test"), "arguments": .object([:]),
        ]))))
        guard case .error(let error) = call.payload else {
            Issue.record("first-party tool was reachable through manager lane")
            return
        }
        #expect(error.code == JSONRPCErrorCode.methodNotFound)
    }
}
