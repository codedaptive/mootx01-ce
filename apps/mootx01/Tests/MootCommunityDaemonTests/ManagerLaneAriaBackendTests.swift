import AriaMCP
import AriaMCPWire
import Foundation
import GeniusLocusKit
import Mootx01TestSupport
import Testing
@testable import MootCommunityDaemon
import ServingLib

private struct NoCommunityTools: CommunityToolHandler {
    func isCommunityTool(_ name: String) -> Bool { false }
    var communityToolList: [ProjectedTool] { [] }
    func dispatch(name: String, arguments: JSONValue, recallPolicy: FirstPartyRecallPolicy) async throws -> JSONValue {
        throw JSONRPCError(code: -32601, message: "No community tools")
    }
}

@Suite("ManagerLaneAriaBackend hosted estates")
struct ManagerLaneAriaBackendTests {
    private func makeBackend() async throws -> ManagerLaneAriaBackend {
        let auth = try managerLaneTestAuthenticator()
        let capability = try await auth.managerLaneCapability()
        let kit = GeniusLocusKit()
        let dispatcher = ARIA_MCPDispatcher(
            info: .init(name: "manager-lane-backend-test", version: "1.1.0"),
            communityHandler: NoCommunityTools()).managerLane(capability, foregroundGate: kit.foregroundGate)
        return ManagerLaneAriaBackend(managerLane: dispatcher, estateKit: kit, estateHosts: [])
    }

    @Test func notificationWithoutParamsHasNoReply() async throws {
        let backend = try await makeBackend()
        let request = JSONRPCRequest(id: nil, method: ServingProfile.mootx01.hostedEstatesMethod, params: nil)
        #expect(await backend.handle(request) == nil)
    }

    @Test func notificationWithParamsHasNoReply() async throws {
        let backend = try await makeBackend()
        let request = JSONRPCRequest(id: nil, method: ServingProfile.mootx01.hostedEstatesMethod, params: .object([:]))
        #expect(await backend.handle(request) == nil)
    }

    @Test func nullIDWithParamsReceivesInvalidParams() async throws {
        let backend = try await makeBackend()
        let request = JSONRPCRequest(id: .null, method: ServingProfile.mootx01.hostedEstatesMethod, params: .object([:]))
        let response = try #require(await backend.handle(request))
        #expect(response.id == .null)
        #expect(response.payload == .error(JSONRPCError(code: -32602, message: "Invalid hosted estates request")))
    }

    @Test func nullIDWithoutParamsReceivesUnavailable() async throws {
        let backend = try await makeBackend()
        let request = JSONRPCRequest(id: .null, method: ServingProfile.mootx01.hostedEstatesMethod, params: nil)
        let response = try #require(await backend.handle(request))
        #expect(response.id == .null)
        #expect(response.payload == .error(JSONRPCError(code: -32603, message: "Hosted estates unavailable")))
    }
}
