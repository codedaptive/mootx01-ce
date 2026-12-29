// HTTPRequestGateHeaderOWSTests.swift
//
// Wire tests for the SP/HTAB-only header whitespace rule (S-672): Host, Origin and
// Authorization values are trimmed of SP and HTAB only, so a value carrying a Unicode
// space is refused, and SP/HTAB around a loopback value is accepted. Bare newline
// refusal is covered by HTTPRequestGateHeadRefusalTests.swift.
// The raw-socket fixtures are gateStartHost and gateRequest (HTTPRequestGateTestsHelpers.swift)
// and gateExchange (gateExchange.swift).

import Testing
import Foundation
@testable import MootManager

@Suite("HTTP request gate — SP/HTAB-only header whitespace (S-672)")
struct HTTPRequestGateHeaderOWSTests {

    @Test(arguments: [("\u{00A0}", ""), ("", "\u{3000}")])
    func originWithUnicodeSpaceIsRefusedAtTheWire(prefix: String, suffix: String) async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }
        let reply = try await gateExchange(port: port, request: gateRequest(
            "GET", "/api/server", headers: [gateLoopbackHost(port),
                ("Origin", "\(prefix)http://127.0.0.1:\(port)\(suffix)")]))
        #expect(reply.status == 403)
        #expect(reply.body == "{\"error\":\"forbidden_origin\"}")
    }

    @Test(arguments: ["localhost\u{00A0}", "\u{00A0}127.0.0.1"])
    func hostWithUnicodeSpaceIsRefusedAtTheWire(value: String) async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }
        let hostValue = value.hasPrefix("\u{00A0}") ? "\(value):\(port)" : value
        let reply = try await gateExchange(port: port, request: gateRequest(
            "GET", "/api/server", headers: [("Host", hostValue)]))
        #expect(reply.status == 421)
        #expect(reply.body == "{\"error\":\"misdirected_request\"}")
    }

    @Test func bearerWithUnicodeSpaceIsRefusedAtTheWire() async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }
        let reply = try await gateExchange(port: port, request: gateRequest(
            "POST", "/api/control/monitoring/on", headers: [gateLoopbackHost(port),
                ("Authorization", "Bearer \u{00A0}\(gateToken)\u{00A0}"), ("Content-Length", "0")]))
        #expect(reply.status == 401)
        #expect(reply.body == "{\"error\":\"unauthorized\"}")
    }

    @Test func spAndHtabAroundHeaderValuesAreAcceptedAtTheWire() async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }
        let reply = try await gateExchange(port: port, request: gateRequest(
            "POST", "/api/control/monitoring/on", headers: [
                ("Host", " 127.0.0.1:\(port)\t"),
                ("Origin", "\t http://localhost:\(port) \t"),
                ("Authorization", "Bearer \(gateToken) \t"), ("Content-Length", "0")]))
        #expect(reply.status == 200)
    }
}
