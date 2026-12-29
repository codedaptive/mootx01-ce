// One suite's tests and the test doubles only it uses, kept whole under the 300-line test rule.
import Foundation
import Testing
import AriaMCPWire
import LoopbackHTTP
@testable import MootCommunityDaemon
import ServingLib

private final class ManagerBackend: ManagerLaneBackend, @unchecked Sendable {
    private let lock = NSLock()
    private var recorded: [String] = []
    private let reply: JSONRPCResponse?
    init(reply: JSONRPCResponse? = nil) { self.reply = reply }
    func isCommunityTool(_ name: String) -> Bool { name == "moot_community_status" || name == "moot_community_capture" }
    func handle(_ request: JSONRPCRequest) async -> JSONRPCResponse? {
        lock.withLock { recorded.append(request.method + ":" + (request.params?.objectValue?["name"]?.stringValue ?? "")) }
        return reply ?? .ok(request.id ?? .null, .string("handled"))
    }
    func latticeResponse() async -> HTTPResponse { HTTPResponse(status: 200) }
    func adminEstatesResponse() async -> HTTPResponse { HTTPResponse(status: 200) }
    func calls() -> [String] { lock.withLock { recorded } }
}

private struct FailingManagerLaneVerifierStore: ManagerLaneVerifierStore {
    struct Failure: Error {}
    func load() async throws -> ManagerLaneVerifier? { throw Failure() }
    func save(_ verifier: ManagerLaneVerifier) async throws { throw Failure() }
}

private func request(method: String = "GET", path: String = "/api/lattice", headers: [String: String] = [:], body: String = "") -> HTTPRequest {
    HTTPRequest(method: method, path: path, query: "", headers: headers, body: Data(body.utf8))
}

private func expectError(_ response: HTTPResponse, status: Int, code: String) {
    #expect(response.status == status)
    #expect(response.headers["Content-Type"] == "application/json")
    #expect(response.body == Data("{\"error\":\"\(code)\"}".utf8))
}

#if canImport(CommonCrypto)
private func setupBody(code: String, verifier: ManagerLaneVerifier) -> String {
    """
    {"code":"\(code)","salt":"\(verifier.salt.base64EncodedString())","iterations":\(verifier.iterations),"storedKey":"\(verifier.storedKey.base64EncodedString())","serverKey":"\(verifier.serverKey.base64EncodedString())"}
    """
}

private func responseFields(_ response: HTTPResponse) throws -> [String: Any] {
    try #require(JSONSerialization.jsonObject(with: response.body) as? [String: Any])
}

private func wireLogin(_ router: ManagerLaneRouter, code: String) async throws -> String {
    let verifier = try managerVerifier()
    let setup = request(method: "POST", path: "/manager/setup", body: setupBody(code: code, verifier: verifier))
    let first = request(method: "POST", path: "/manager/auth/start", body: #"{"clientFirst":"n,,n=,r=\#(managerClientNonce)"}"#)
    let setupResponse = await router.route(setup)
    #expect(setupResponse.status == 204)
    #expect(setupResponse.body.isEmpty)
    let startResponse = await router.route(first)
    #expect(startResponse.status == 200)
    let start = try responseFields(startResponse)
    let exchange = try #require(start["exchange"] as? String)
    let serverFirst = try #require(start["serverFirst"] as? String)
    let (clientFinal, signature) = try managerClientFinal(serverFirst: serverFirst)
    let finish = request(method: "POST", path: "/manager/auth/finish", body: #"{"exchange":"\#(exchange)","clientFinal":"\#(clientFinal)"}"#)
    for sent in [setup, first, finish] {
        #expect(sent.body.range(of: Data(managerPassword.utf8)) == nil)
        for (name, value) in sent.headers {
            #expect(!name.contains(managerPassword))
            #expect(!value.contains(managerPassword))
        }
    }
    let finishResponse = await router.route(finish)
    #expect(finishResponse.status == 200)
    let result = try responseFields(finishResponse)
    #expect(result["serverFinal"] as? String == signature)
    #expect(result["expiresIn"] as? Int == 1800)
    return try #require(result["token"] as? String)
}
#endif

@Suite("ManagerLane router")
struct ManagerLaneRouterTests {
    @Test func originRejectedBeforeAuthentication() async {
        let router = ManagerLaneRouter(gate: managerTestGate(), backend: ManagerBackend())
        expectError(await router.route(request(headers: ["origin": "https://example.test", "host": "evil.example"])), status: 403, code: "forbidden_origin")
    }

    @Test func nonLoopbackHostIs421() async {
        let router = ManagerLaneRouter(gate: managerTestGate(), backend: ManagerBackend())
        for host in ["evil.example", "evil.example:4242", "127.0.0.1.evil.example", "localhost:65536", "localhost:000080", "[::2]"] {
            expectError(await router.route(request(headers: ["host": host])), status: 421, code: "misdirected_request")
        }
        for host in ["127.0.0.1", "127.0.0.1:53127", "LOCALHOST:80", "localhost:00080", "[::1]:8080", " localhost "] {
            expectError(await router.route(request(headers: ["host": host])), status: 401, code: "token_required")
        }
    }

    @Test func truncatedBodyIs413() async {
        let router = ManagerLaneRouter(gate: managerTestGate(), backend: ManagerBackend())
        let truncated = HTTPRequest(method: "POST", path: "/manager/setup", query: "", headers: [:], body: Data("{}".utf8), contentLength: 10)
        expectError(await router.route(truncated), status: 413, code: "payload_too_large")
    }

    @Test func missingAndUnknownBearer() async {
        let router = ManagerLaneRouter(gate: managerTestGate(), backend: ManagerBackend())
        expectError(await router.route(request()), status: 401, code: "token_required")
        expectError(await router.route(request(headers: ["authorization": "Bearer unknown"])), status: 401, code: "token_invalid")
    }

    #if canImport(CommonCrypto)
    @Test func verifierStoreFailureMakesAuthStartUnavailable() async {
        let gate = ManagerLaneGate(store: FailingManagerLaneVerifierStore(), randomBytes: { count in
            [UInt8](repeating: 1, count: count)
        })
        let router = ManagerLaneRouter(gate: gate, backend: ManagerBackend())
        let first = request(method: "POST", path: "/manager/auth/start", body: #"{"clientFirst":"n,,n=,r=AQEBAQEBAQEBAQEBAQEBAQEB"}"#)
        expectError(await router.route(first), status: 503, code: "unavailable")
    }

    @Test func passwordNeverOnWireAndExchangeAuthenticates() async throws {
        let gate = managerTestGate()
        let router = ManagerLaneRouter(gate: gate, backend: ManagerBackend())
        let token = try await wireLogin(router, code: try await gate.openSetupWindow())
        #expect(await router.route(request(headers: ["authorization": "Bearer \(token)"])).status == 200)
    }

    @Test func scopeAndGetRoutingWithToken() async throws {
        let gate = managerTestGate()
        let backend = ManagerBackend()
        let router = ManagerLaneRouter(gate: gate, backend: backend)
        let token = try await wireLogin(router, code: try await gate.openSetupWindow())
        let headers = ["authorization": "Bearer \(token)"]
        for body in [#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"moot_community_capture"}}"#, #"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"moot_file_memory"}}"#, #"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#, #"{"jsonrpc":"2.0","id":1,"method":"initialize"}"#] {
            expectError(await router.route(request(method: "POST", path: "/mcp", headers: headers, body: body)), status: 403, code: "not_in_scope")
            #expect(backend.calls().isEmpty)
        }
        for body in [#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#, #"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"moot_memory_search"}}"#, #"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"moot_community_status"}}"#] {
            #expect(await router.route(request(method: "POST", path: "/mcp", headers: headers, body: body)).status == 200)
        }
        #expect(backend.calls() == ["ping:", "tools/call:moot_memory_search", "tools/call:moot_community_status"])
        #expect(await router.route(request(path: "/api/lattice", headers: headers)).status == 200)
        #expect(await router.route(request(path: "/api/admin/estates", headers: headers)).status == 200)
        expectError(await router.route(request(path: "/other", headers: headers)), status: 404, code: "not_found")
        expectError(await router.route(request(method: "POST", path: "/other", headers: headers)), status: 404, code: "not_found")
        expectError(await router.route(request(method: "DELETE", headers: headers)), status: 405, code: "method_not_allowed")
    }

    @Test func setupShapeAndVerifierErrors() async throws {
        let gate = managerTestGate()
        let router = ManagerLaneRouter(gate: gate, backend: ManagerBackend())
        let code = try await gate.openSetupWindow()
        let verifier = try managerVerifier()
        let valid = setupBody(code: code, verifier: verifier)
        for body in ["not json", "{}", #"{"code":"x","salt":"!","iterations":1,"storedKey":"AA==","serverKey":"AA=="}"#, String(valid.dropLast()) + #", "extra":"x"}"#] {
            expectError(await router.route(request(method: "POST", path: "/manager/setup", body: body)), status: 400, code: "bad_request")
        }
        let bad = #"{"code":"\#(code)","salt":"AA==","iterations":1,"storedKey":"\#(verifier.storedKey.base64EncodedString())","serverKey":"\#(verifier.serverKey.base64EncodedString())"}"#
        expectError(await router.route(request(method: "POST", path: "/manager/setup", body: bad)), status: 400, code: "bad_verifier")
        #expect(await router.route(request(method: "POST", path: "/manager/setup", body: valid)).status == 204)
    }

    @Test func setupThrottledWithRetryAfter() async throws {
        let gate = managerTestGate()
        let router = ManagerLaneRouter(gate: gate, backend: ManagerBackend())
        _ = try await gate.openSetupWindow()
        let wrong = request(method: "POST", path: "/manager/setup", body: setupBody(code: "wrong", verifier: try managerVerifier()))
        for _ in 0..<5 { expectError(await router.route(wrong), status: 403, code: "setup_refused") }
        let response = await router.route(wrong)
        expectError(response, status: 429, code: "throttled")
        #expect(response.headers["Retry-After"] == "30")
    }

    @Test func exchangeWireRejectsMalformedMessages() async throws {
        let gate = managerTestGate()
        let router = ManagerLaneRouter(gate: gate, backend: ManagerBackend())
        try await managerSet(gate)
        for body in ["{}", #"{"clientFirst":"y,,n=,r=AQEBAQEBAQEBAQEBAQEBAQEB"}"#, #"{"clientFirst":"n,,n=user,r=AQEBAQEBAQEBAQEBAQEBAQEB"}"#, #"{"clientFirst":"n,,n=,r=YQ=="}"#, #"{"clientFirst":"n,,n=,r=AQEBAQEBAQEBAQEBAQEBAQEB","extra":1}"#] {
            expectError(await router.route(request(method: "POST", path: "/manager/auth/start", body: body)), status: 400, code: "bad_request")
        }
        let first = try await gate.startExchange(clientFirst: "n,,n=,r=\(managerClientNonce)")
        let badFinal = #"{"exchange":"\#(first.exchange)","clientFinal":"c=biws,r=wrong,p=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="}"#
        expectError(await router.route(request(method: "POST", path: "/manager/auth/finish", body: badFinal)), status: 400, code: "bad_request")
        expectError(await router.route(request(method: "POST", path: "/manager/auth/finish", body: badFinal)), status: 401, code: "exchange_invalid")
    }

    @Test func rpcReplyDoubleLeavesAsItsEncodedBytes() async throws {
        let gate = managerTestGate()
        let router = ManagerLaneRouter(gate: gate, backend: ManagerBackend(reply: .ok(.integer(1), .double(0.1))))
        let token = try await wireLogin(router, code: try await gate.openSetupWindow())
        let response = await router.route(request(method: "POST", path: "/mcp", headers: ["authorization": "Bearer \(token)"], body: #"{"jsonrpc":"2.0","id":1,"method":"ping"}"#))
        #expect(response.status == 200)
        #expect(response.headers["Content-Type"] == "application/json")
        #expect(response.body == Data(#"{"jsonrpc":"2.0","id":1,"result":0.10000000000000001}"#.utf8))
    }

    @Test func rpcBodyThatIsNotARequestIs400() async throws {
        let gate = managerTestGate()
        let backend = ManagerBackend()
        let router = ManagerLaneRouter(gate: gate, backend: backend)
        let token = try await wireLogin(router, code: try await gate.openSetupWindow())
        let headers = ["authorization": "Bearer \(token)"]
        let prefix = #"{"jsonrpc":"2.0","id":1,"method":"ping","params":"#
        let tooDeep = prefix + String(repeating: "[", count: 127) + String(repeating: "]", count: 127) + "}"
        for body in ["not json", "[]", #"{"jsonrpc":"1.0","id":1,"method":"ping"}"#, #"{"id":1,"method":"ping"}"#, #"{"jsonrpc":"2.0","id":1,"method":7}"#, #"{"jsonrpc":"2.0","id":1}"#, tooDeep] {
            expectError(await router.route(request(method: "POST", path: "/mcp", headers: headers, body: body)), status: 400, code: "bad_request")
            #expect(backend.calls().isEmpty)
        }
        let deepest = prefix + String(repeating: "[", count: 126) + String(repeating: "]", count: 126) + "}"
        #expect(await router.route(request(method: "POST", path: "/mcp", headers: headers, body: deepest)).status == 200)
        #expect(backend.calls() == ["ping:"])
    }
    #endif
}
