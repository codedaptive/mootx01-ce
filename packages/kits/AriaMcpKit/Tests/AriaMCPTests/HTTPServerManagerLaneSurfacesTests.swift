import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import LoopbackHTTP
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

private struct ManagerLaneNoTools: CommunityToolHandler {
    func isCommunityTool(_ name: String) -> Bool { false }
    var communityToolList: [ProjectedTool] { [] }
    func dispatch(name: String, arguments: JSONValue, recallPolicy: FirstPartyRecallPolicy) async throws -> JSONValue { .null }
}

private struct ManagerLaneFailure: Error, CustomStringConvertible {
    var description: String { "failure containing setup-secret-9284" }
}

private actor ManagerLaneOpener: ManagerSetupWindowOpener {
    private(set) var calls = 0
    let throwsError: Bool
    init(throwsError: Bool = false) { self.throwsError = throwsError }
    func openManagerSetupWindow() async throws -> ManagerSetupCode {
        calls += 1
        if throwsError { throw ManagerLaneFailure() }
        return ManagerSetupCode("setup-secret-9284")
    }
}

private final class ManagerLaneLines: @unchecked Sendable {
    private let lock = NSLock()
    private var storage: [String] = []
    func append(_ line: String) {
        lock.lock()
        defer { lock.unlock() }
        storage.append(line)
    }
    var lines: [String] {
        lock.lock()
        defer { lock.unlock() }
        return storage
    }
}

@Suite("HTTP server manager lane surfaces")
struct HTTPServerManagerLaneSurfacesTests {
    typealias Auth = FirstPartyAuthServerTests
    private let body = #"{"jsonrpc":"2.0","id":1,"method":"mootx01/manager/open-setup-window"}"#
    private var dispatcher: ARIA_MCPDispatcher {
        .init(info: .init(name: "ARIA_MCP", version: "test"), communityHandler: ManagerLaneNoTools())
    }

    @Test func w1AuthenticatedSetupWindowIsSealed() async throws {
        #expect(ServingProfile.mootx01.openManagerSetupWindowMethod == "mootx01/manager/open-setup-window")
        let descriptor = Auth.signedDescriptor()
        let (auth, _) = Auth.makeServer(descriptor: descriptor)
        let (session, key) = try await Auth.handshake(auth, descriptor: descriptor)
        let opener = ManagerLaneOpener()
        let request = firstPartySignedRequest(sessionIdentifier: session, sessionKey: key, sequence: 1, body: body)
        let response = await HTTPServer.routeFirstParty(request, dispatcher: dispatcher, auth: auth, managerSetupWindowOpener: opener)
        #expect(response.status == 200)
        #expect(response.headers.keys.contains { $0.lowercased() == "mootx01-response-mac" })
        let json = try JSONValue.parse(response.body)
        #expect(json.objectValue?["result"]?.objectValue?["setup_code"] == .string("setup-secret-9284"))
        #expect(await opener.calls == 1)
    }

    @Test func w2PlainLaneRejectsSetupWindow() async throws {
        let request = HTTPRequest(method: "POST", path: "/mcp", query: "", headers: [:], body: Data(body.utf8))
        let response = await HTTPServer.route(request, dispatcher: dispatcher)
        let json = try JSONValue.parse(response.body)
        #expect(json.objectValue?["error"]?.objectValue?["code"] == .integer(-32601))
    }

    @Test func w3RestrictedSessionRejectsSetupWindow() async throws {
        let descriptor = Auth.signedDescriptor()
        let (auth, _) = Auth.makeServer(descriptor: descriptor)
        let (session, key) = try await Auth.handshake(auth, descriptor: descriptor)
        let prior = firstPartySignedRequest(sessionIdentifier: session, sessionKey: key, sequence: 1)
        let verified = try await auth.authenticate(prior)
        #expect(await auth.restrictRecallToExportable(authenticated: verified))
        let opener = ManagerLaneOpener()
        let request = firstPartySignedRequest(sessionIdentifier: session, sessionKey: key, sequence: 2, body: body)
        let response = await HTTPServer.routeFirstParty(request, dispatcher: dispatcher, auth: auth, managerSetupWindowOpener: opener)
        let json = try JSONValue.parse(response.body)
        #expect(json.objectValue?["error"]?.objectValue?["code"] == .integer(-32601))
        #expect(await opener.calls == 0)
    }

    @Test func w4ForgedMACCannotOpenWindow() async throws {
        let descriptor = Auth.signedDescriptor()
        let (auth, _) = Auth.makeServer(descriptor: descriptor)
        let (session, _) = try await Auth.handshake(auth, descriptor: descriptor)
        let opener = ManagerLaneOpener()
        let request = firstPartySignedRequest(sessionIdentifier: session, sessionKey: Array(repeating: 0, count: 32), sequence: 1, body: body)
        let response = await HTTPServer.routeFirstParty(request, dispatcher: dispatcher, auth: auth, managerSetupWindowOpener: opener)
        #expect(response.status == 401)
        #expect(await opener.calls == 0)
    }

    @Test func w5ParametersAreInvalid() async throws {
        let descriptor = Auth.signedDescriptor()
        let (auth, _) = Auth.makeServer(descriptor: descriptor)
        let (session, key) = try await Auth.handshake(auth, descriptor: descriptor)
        let opener = ManagerLaneOpener()
        let request = firstPartySignedRequest(sessionIdentifier: session, sessionKey: key, sequence: 1,
            body: #"{"jsonrpc":"2.0","id":1,"method":"mootx01/manager/open-setup-window","params":{}}"#)
        let response = await HTTPServer.routeFirstParty(request, dispatcher: dispatcher, auth: auth, managerSetupWindowOpener: opener)
        let json = try JSONValue.parse(response.body)
        #expect(response.headers.keys.contains { $0.lowercased() == "mootx01-response-mac" })
        #expect(json.objectValue?["error"]?.objectValue?["code"] == .integer(-32602))
        #expect(json.objectValue?["error"]?.objectValue?["message"] == .string("Invalid manager setup window request"))
        #expect(await opener.calls == 0)
    }

    @Test func w6SetupCodeIsRedactedFromLogsAndErrors() async throws {
        let descriptor = Auth.signedDescriptor()
        let (auth, _) = Auth.makeServer(descriptor: descriptor)
        let (session, key) = try await Auth.handshake(auth, descriptor: descriptor)
        let lines = ManagerLaneLines()
        let success = ManagerLaneOpener()
        let failure = ManagerLaneOpener(throwsError: true)
        let code = ManagerSetupCode("setup-secret-9284")
        #expect(code.value == "setup-secret-9284")
        #expect("\(code)" == "ManagerSetupCode(<redacted>)")
        #expect(String(describing: code) == "ManagerSetupCode(<redacted>)")
        #expect(String(reflecting: code) == "ManagerSetupCode(<redacted>)")
        try await StderrLogger.$lineObserver.withValue({ lines.append($0) }) {
            Logging.stderr.log("manager lane observer probe")
            let first = firstPartySignedRequest(sessionIdentifier: session, sessionKey: key, sequence: 1, body: body)
            let successResponse = await HTTPServer.routeFirstParty(first, dispatcher: dispatcher, auth: auth, managerSetupWindowOpener: success)
            #expect(successResponse.status == 200)
            let second = firstPartySignedRequest(sessionIdentifier: session, sessionKey: key, sequence: 2, body: body)
            let errorResponse = await HTTPServer.routeFirstParty(second, dispatcher: dispatcher, auth: auth, managerSetupWindowOpener: failure)
            let errorText = try #require(String(data: errorResponse.body, encoding: .utf8))
            #expect(!errorText.contains("setup-secret-9284"))
            let json = try JSONValue.parse(errorResponse.body)
            #expect(json.objectValue?["error"]?.objectValue?["code"] == .integer(-32603))
            #expect(json.objectValue?["error"]?.objectValue?["message"] == .string("Manager setup window unavailable"))
        }
        #expect(lines.lines.contains { $0.contains("manager lane observer probe") })
        #expect(!lines.lines.contains { $0.contains("setup-secret-9284") })
        #expect(await success.calls == 1)
        #expect(await failure.calls == 1)
    }
}
