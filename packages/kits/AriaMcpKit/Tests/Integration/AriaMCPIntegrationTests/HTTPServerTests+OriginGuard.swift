// HTTPServerTests: the Origin guard (cross-origin and loopback-prefix spoofs refused,
// loopback allowed) and the JSON-RPC parse error for a malformed body.

import Testing
import Foundation
@testable import AriaMCP

extension HTTPServerTests {

    // MARK: - Origin guard and malformed bodies

    @Test func httpCrossOriginIsRejected() async throws {
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(dispatcher)
        defer { stop() }

        // A browser tab reaching the loopback endpoint via DNS rebinding carries
        // the attacker's domain as Origin → 403 before any dispatch.
        let reqBody = #"{"jsonrpc":"2.0","id":9,"method":"tools/list"}"#
        let result = try #require(httpRequest(port: port, method: "POST", body: reqBody, origin: "http://evil.example.com"))
        #expect(result.status == 403)
    }

    /// Loopback-prefix spoofing: attacker registers `localhost.evil` (or
    /// `127.0.0.1.evil`) as a domain that DNS-resolves to 127.0.0.1. A page
    /// served from that domain carries it as Origin. A prefix check would
    /// allow this; the URL-parsed host comparison rejects it.
    @Test func httpLoopbackPrefixSpoofOriginIsRejected() async throws {
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(dispatcher)
        defer { stop() }

        let reqBody = #"{"jsonrpc":"2.0","id":9,"method":"tools/list"}"#
        for origin in ["http://localhost.evil", "http://127.0.0.1.evil", "http://[::1].evil",
                       "https://localhost.attacker.test", "http://localhost@evil.example"] {
            let result = try #require(httpRequest(port: port, method: "POST", body: reqBody, origin: origin))
            #expect(result.status == 403, "spoofed origin \(origin) must be rejected")
        }
    }

    @Test func httpLoopbackOriginIsAllowed() async throws {
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(dispatcher)
        defer { stop() }

        // A loopback Origin is fine (a future local web UI / same-host tool).
        let reqBody = #"{"jsonrpc":"2.0","id":10,"method":"tools/list"}"#
        let result = try #require(httpRequest(port: port, method: "POST", body: reqBody, origin: "http://127.0.0.1:4242"))
        #expect(result.status == 200)
    }

    @Test func httpMalformedBodyReturnsJSONRPCParseError() async throws {
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(dispatcher)
        defer { stop() }

        // Not JSON. The transport mirrors StdioServer: HTTP 200 carrying a
        // JSON-RPC parse error (code -32700) with a null id.
        let result = try #require(httpRequest(port: port, method: "POST", body: "this is not json"))
        #expect(result.status == 200)
        let json = try #require(try JSONSerialization.jsonObject(with: result.body) as? [String: Any])
        let error = try #require(json["error"] as? [String: Any])
        #expect((error["code"] as? Int) == -32700)
    }
}
