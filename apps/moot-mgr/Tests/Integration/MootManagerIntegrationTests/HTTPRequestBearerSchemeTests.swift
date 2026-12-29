// Wire fixtures are in HTTPRequestGateTestsHelpers.swift and gateExchange.swift.

import Testing
import Foundation
@testable import MootManager

@Suite("HTTP control — Bearer scheme case")
struct HTTPRequestBearerSchemeTests {
    @Test(arguments: ["Bearer", "bearer", "BEARER", "bEaReR"])
    func bearerSchemeIsCaseInsensitiveAtTheWire(scheme: String) async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }
        let reply = try await gateExchange(port: port, request: gateRequest(
            "POST", "/api/control/monitoring/on", headers: [gateLoopbackHost(port),
                ("Content-Length", "0"), ("Authorization", "\(scheme) \(gateToken)")]))
        #expect(reply.status == 200)
    }

    @Test func bearerSchemeNeedsSpaceSeparator() async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }
        let reply = try await gateExchange(port: port, request: gateRequest(
            "POST", "/api/control/monitoring/on", headers: [gateLoopbackHost(port),
                ("Content-Length", "0"), ("Authorization", "Bearer\t\(gateToken)")]))
        #expect(reply.status == 401)
        #expect(reply.body == "{\"error\":\"unauthorized\"}")
    }
}
