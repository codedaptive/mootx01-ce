// Wire fixtures are in HTTPRequestGateTestsHelpers.swift and gateExchange.swift.

import Testing
import Foundation
@testable import MootManager

@Suite("HTTP request gate — header names are tokens")
struct HTTPRequestGateHeaderNameTests {
    /// Twin of Rust `non_token_header_name_gets_no_reply_at_the_wire`.
    @Test(arguments: [
        ("Host\u{00A0}", "evil.example.com"),
        ("X\u{00A0}Probe", "1"),
        ("X(Probe)", "1"),
        ("X@Probe", "1"),
        ("X/Probe", "1"),
        ("X\"Probe", "1"),
    ])
    func nonTokenHeaderNameGetsNoReplyAtTheWire(name: String, value: String) async throws {
        try await assertHeadGetsNoReply(id: name, raw:
            "GET /api/server HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\(name): \(value)\r\n\r\n")
    }

    /// Twin of Rust `non_token_header_name_with_foreign_host_gets_no_reply`.
    @Test func nonTokenHeaderNameWithForeignHostGetsNoReply() async throws {
        try await assertHeadGetsNoReply(id: "foreign Host", raw:
            "GET /api/server HTTP/1.1\r\nHost: evil.example.com\r\nX(Probe): 1\r\n\r\n")
    }

    @Test func tokenHeaderNameIsAcceptedAtTheWire() async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }
        let reply = try await gateExchange(port: port, request: gateRequest(
            "GET", "/api/server", headers: [gateLoopbackHost(port), ("X-!#$%&'*+.^_`|~9", "1")]))
        #expect(reply.status == 200)
    }
}
