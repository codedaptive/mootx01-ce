// Wire fixtures are in HTTPRequestGateTestsHelpers.swift and gateExchange.swift.

import Testing
import Foundation
@testable import MootManager

@Suite("HTTP request line — SP only")
struct HTTPRequestLineTests {
    @Test(arguments: ["\t", "\u{0B}", "\u{0C}", "\u{00A0}"])
    func requestLineSplitsOnSpaceOnlyAtTheWire(separator: String) async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }
        let request = Array("GET\(separator)/api/server HTTP/1.1\r\nHost: 127.0.0.1:\(port)\r\n\r\n".utf8)
        let reply = try await gateExchange(port: port, request: request)
        #expect(reply.status == 404)
    }

    @Test func requestLineRunOfSpacesIsOneSeparator() async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }
        let request = Array("GET  /api/server HTTP/1.1\r\nHost: 127.0.0.1:\(port)\r\n\r\n".utf8)
        let reply = try await gateExchange(port: port, request: request)
        #expect(reply.status == 200)
    }
}
