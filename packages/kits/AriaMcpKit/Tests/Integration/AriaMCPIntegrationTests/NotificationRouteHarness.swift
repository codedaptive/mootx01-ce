// NotificationRouteHarness.swift: a handshaken first-party session that routes signed requests and checks sealed
// responses, shared by the restrict-recall and setup-window notification suites.

import Foundation
import Testing
import LoopbackHTTP
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

private struct NotificationNoTools: CommunityToolHandler {
    func isCommunityTool(_ name: String) -> Bool { false }
    var communityToolList: [ProjectedTool] { [] }
    func dispatch(name: String, arguments: JSONValue, recallPolicy: FirstPartyRecallPolicy) async throws -> JSONValue { .null }
}

struct NotificationRouteHarness {
    typealias Auth = FirstPartyServerFixtures
    let auth: FirstPartyAuthServer
    let session: [UInt8]
    let key: [UInt8]
    let opener = NotificationSetupOpener()
    private let dispatcher = ARIA_MCPDispatcher(
        info: .init(name: "ARIA_MCP", version: "test"), communityHandler: NotificationNoTools())

    static func make() async throws -> Self {
        let descriptor = Auth.signedDescriptor()
        let (auth, _) = Auth.makeServer(descriptor: descriptor)
        let (session, key) = try await Auth.handshake(auth, descriptor: descriptor)
        return Self(auth: auth, session: session, key: key)
    }

    func call(_ body: String, sequence: UInt64) async -> HTTPResponse {
        let request = firstPartySignedRequest(sessionIdentifier: session, sessionKey: key, sequence: sequence, body: body)
        return await HTTPServer.routeFirstParty(request, dispatcher: dispatcher, auth: auth, managerSetupWindowOpener: opener)
    }

    func expectSealed(_ response: HTTPResponse, sequence: UInt64, status: UInt16, contentType: String, body: Data) {
        #expect(response.status == Int(status))
        #expect(response.body == body)
        #expect((response.headers.first { $0.key.lowercased() == "content-type" }?.value ?? "") == contentType)
        let expected = FirstPartyAuthProtocol.responseMAC(
            sessionKey: key, sessionIdentifier: session, sequence: sequence,
            status: status, contentType: contentType, body: body, profile: .mootx01)
        #expect(response.headers.first { $0.key.lowercased() == "mootx01-response-mac" }?.value == FirstPartyAuthProtocol.base64URLEncode(expected))
    }

    func expectEmpty(_ response: HTTPResponse, sequence: UInt64) {
        expectSealed(response, sequence: sequence, status: 204, contentType: "", body: Data())
    }

    func expectJSON(_ response: HTTPResponse, sequence: UInt64, value: JSONValue) throws {
        expectSealed(response, sequence: sequence, status: 200, contentType: "application/json", body: response.body)
        #expect(try JSONValue.parse(response.body) == value)
    }

    func restrict() async throws {
        let response = await call(#"{"jsonrpc":"2.0","id":1,"method":"mootx01/session/restrict-recall-to-exportable"}"#, sequence: 1)
        try expectJSON(response, sequence: 1, value: .object([
            "jsonrpc": .string("2.0"), "id": .integer(1), "result": .object(["restricted": .bool(true)])
        ]))
    }
}
