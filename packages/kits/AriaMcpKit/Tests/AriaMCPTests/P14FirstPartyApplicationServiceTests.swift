import Foundation
import Testing
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

private actor P14ApplicationService: FirstPartyApplicationService {
    var calls = 0
    func handle(_ request: JSONRPCRequest) async -> JSONRPCResponse? {
        guard request.method == "sync/now", let id = request.id else { return nil }
        calls += 1
        return .ok(id, .object(["acknowledged": .bool(true)]))
    }
    func shutdown() async {}
}
private struct P14NoTools: CommunityToolHandler {
    func isCommunityTool(_ name: String) -> Bool { false }
    var communityToolList: [ProjectedTool] { [] }
    func dispatch(name: String, arguments: JSONValue, recallPolicy: FirstPartyRecallPolicy) async throws -> JSONValue { .null }
}
@Suite("P14 first-party application service authentication")
struct P14FirstPartyApplicationServiceTests {
    typealias Auth = FirstPartyAuthServerTests
    private var dispatcher: ARIA_MCPDispatcher {
        .init(info: .init(name: "ARIA_MCP", version: "1.1.0"), communityHandler: P14NoTools())
    }
    @Test func authenticatedHTTPDispatchReachesServiceAndSealsResponse() async throws {
        let descriptor = Auth.signedDescriptor()
        let (auth, _) = Auth.makeServer(descriptor: descriptor)
        let (session, key) = try await Auth.handshake(auth, descriptor: descriptor)
        let service = P14ApplicationService()
        let request = firstPartySignedRequest(sessionIdentifier: session, sessionKey: key, sequence: 1,
            body: #"{"jsonrpc":"2.0","id":1,"method":"sync/now","params":{"backendName":"cloudkit","direction":"push-and-pull"}}"#)
        let response = await HTTPServer.routeFirstParty(request, dispatcher: dispatcher, auth: auth, applicationService: service)
        #expect(response.status == 200)
        #expect(response.headers.keys.contains { $0.lowercased() == "mootx01-response-mac" })
        #expect(await service.calls == 1)
    }
    @Test func forgedRequestCannotReachService() async throws {
        let descriptor = Auth.signedDescriptor()
        let (auth, _) = Auth.makeServer(descriptor: descriptor)
        let (session, _) = try await Auth.handshake(auth, descriptor: descriptor)
        let service = P14ApplicationService()
        let request = firstPartySignedRequest(sessionIdentifier: session, sessionKey: Array(repeating: 0, count: 32), sequence: 1,
            body: #"{"jsonrpc":"2.0","id":1,"method":"sync/now"}"#)
        let response = await HTTPServer.routeFirstParty(request, dispatcher: dispatcher, auth: auth, applicationService: service)
        #expect(response.status == 401); #expect(await service.calls == 0)
    }
    @Test func restrictedLANSessionCannotDriveSync() async throws {
        let descriptor = Auth.signedDescriptor()
        let (auth, _) = Auth.makeServer(descriptor: descriptor)
        let (session, key) = try await Auth.handshake(auth, descriptor: descriptor)
        let prior = firstPartySignedRequest(sessionIdentifier: session, sessionKey: key, sequence: 1)
        let verified = try await auth.authenticate(prior)
        #expect(await auth.restrictRecallToExportable(authenticated: verified))
        let service = P14ApplicationService()
        let request = firstPartySignedRequest(sessionIdentifier: session, sessionKey: key, sequence: 2,
            body: #"{"jsonrpc":"2.0","id":2,"method":"sync/now"}"#)
        _ = await HTTPServer.routeFirstParty(request, dispatcher: dispatcher, auth: auth, applicationService: service)
        #expect(await service.calls == 0)
    }
}
