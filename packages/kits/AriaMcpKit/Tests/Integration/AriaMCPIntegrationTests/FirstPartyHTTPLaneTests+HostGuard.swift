import Testing
import Foundation
import ServingLib
@_spi(FirstPartyTestRoot) @testable import AriaMCP

extension FirstPartyHTTPLaneTests {
    @Test(arguments: [
        ("POST", ServingProfile.mootx01.challengePath), ("POST", "/mcp/first-party"),
        ("GET", "/mcp/first-party"), ("PUT", "/mcp/first-party"),
        ("DELETE", "/mcp/first-party"), ("OPTIONS", "/mcp/first-party")
    ],["evil.example", "localhost:000001"])
    func firstPartyForeignHostIsRefusedBeforeTheBody(route: (String, String), host: String) async throws {
        let (method, path) = route
        let clock = ManualClock()
        let counter = RandomCounter()
        let auth = FirstPartyAuthServer(
            testRoot: Vectors.fixedRoot,
            descriptor: ServerFixtures.signedDescriptor(), serverName: "ARIA_MCP",
            now: { clock.seconds }, randomBytes: { counter.next($0) }
        )
        let (port, stop) = try startServing(try await makeDispatcher(), firstPartyAuth: auth)
        defer { stop() }
        let raw = "\(method) \(path) HTTP/1.1\r\nHost: \(host)\r\nContent-Length: 1048576\r\n\r\n"
        let response = try #require(HTTPServerTests().rawSocketRequest(port: port, rawRequest: raw, timeoutMs: 10_000))
        let text = String(decoding: response, as: UTF8.self)
        #expect(text.hasPrefix("HTTP/1.1 421"))
        #expect(text.components(separatedBy: "\r\n\r\n").dropFirst().joined(separator: "\r\n\r\n") == #"{"error":"misdirected_request"}"#)
    }

    @Test func firstPartyMisdirectedHostCountsOnce() async throws {
        try await #expect(processExitsWith: .success) {
            let suite = FirstPartyHTTPLaneTests()
            let clock = ManualClock()
            let counter = RandomCounter()
            let auth = FirstPartyAuthServer(
                testRoot: Vectors.fixedRoot,
                descriptor: ServerFixtures.signedDescriptor(), serverName: "ARIA_MCP",
                now: { clock.seconds }, randomBytes: { counter.next($0) }
            )
            let (port, stop) = try suite.startServing(try await suite.makeDispatcher(), firstPartyAuth: auth)
            defer { stop() }
            let raw = "POST \(ServingProfile.mootx01.challengePath) HTTP/1.1\r\nHost: evil.example\r\nContent-Length: 0\r\n\r\n"
            let before4xx = global4xxCounter.load(ordering: .relaxed)
            let beforeRPC = globalRPCCounter.load(ordering: .relaxed)
            let response = try #require(send(port: port, raw: raw))
            #expect(response.hasPrefix("HTTP/1.1 421"))
            #expect(global4xxCounter.load(ordering: .relaxed) == before4xx + 1)
            #expect(globalRPCCounter.load(ordering: .relaxed) == beforeRPC + 1)
        }
    }

    @Test(arguments: [
        (host: "127.0.0.1", origin: "https://evil.example", status: "HTTP/1.1 403",
         body: #"{"error":"forbidden_origin"}"#),
        (host: "evil.example", origin: "https://evil.example", status: "HTTP/1.1 421",
         body: #"{"error":"misdirected_request"}"#),
    ])
    func firstPartyRequestWithForeignOriginIsRefusedBeforeTheLane(
        row: (host: String, origin: String, status: String, body: String)
    ) async throws {
        let auth = FirstPartyAuthServer(
            testRoot: Vectors.fixedRoot,
            descriptor: ServerFixtures.signedDescriptor(), serverName: "ARIA_MCP",
            now: { 1_766_000_000 }, randomBytes: { Array(repeating: 7, count: $0) }
        )
        let (port, stop) = try startServing(try await makeDispatcher(), firstPartyAuth: auth)
        defer { stop() }

        let body = #"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#
        let raw = "POST /mcp/first-party HTTP/1.1\r\nHost: \(row.host)\r\nOrigin: \(row.origin)\r\nContent-Type: application/json\r\nContent-Length: \(body.utf8.count)\r\n\r\n\(body)"
        let response = try #require(send(port: port, raw: raw))
        #expect(statusLine(response).hasPrefix(row.status), "got: \(response)")
        #expect(response.components(separatedBy: "\r\n\r\n").last == row.body)
    }
}
