// HTTPRequestGateTests+Boundary.swift
//
// Boundary and sweep vectors for the request gate in contract loopback-consumers
// (docs/reference/LOOPBACKHTTP_SPEC.md §6 and §7), beyond T1-T14.

import Testing
import Foundation
@testable import MootManager
@testable import MootManagerTestSupport

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension HTTPRequestGateTests {

    // MARK: Boundary and sweep vectors (contract text beyond T1-T14)

    @Test("Absent Host and absent Origin are allowed (curl and native clients)")
    func absentHostAndOriginAllowed() async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }

        let reply = try await gateExchange(port: port, request: gateRequest(
            "GET", "/api/server"))
        expectServedWithoutCORS(reply, vector: "absent Host and Origin")
    }

    @Test("Host and Origin of only SP count as absent after the SP/HTAB trim, so both are allowed")
    func whitespaceHostAndOriginAllowed() async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }

        let reply = try await gateExchange(port: port, request: gateRequest(
            "GET", "/api/server",
            headers: [("Host", "   "), ("Origin", "   ")]))
        expectServedWithoutCORS(reply, vector: "whitespace Host and Origin")
    }

    @Test("Non-loopback Host is 421 for every method, not only GET",
          arguments: ["GET", "POST", "PUT", "DELETE", "OPTIONS", "HEAD", "PATCH"])
    func nonLoopbackHostIs421ForEveryMethod(method: String) async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }

        let reply = try await gateExchange(port: port, request: gateRequest(
            method, "/api/server",
            headers: [("Host", "evil.example.com"), ("Content-Length", "0")]))
        #expect(reply.status == 421,
                "\(method) with Host evil: status \(reply.status), want 421; readErrno=\(reply.readErrno)")
        #expect(!reply.hasHeader("access-control-allow-origin"),
                "\(method) with Host evil: Access-Control-Allow-Origin must never be emitted")
    }

    @Test("Non-loopback Origin is 403 for every method, not only control POST and SSE",
          arguments: ["GET", "POST", "PUT", "DELETE", "OPTIONS", "HEAD", "PATCH"])
    func nonLoopbackOriginIs403ForEveryMethod(method: String) async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }

        let reply = try await gateExchange(port: port, request: gateRequest(
            method, "/api/server",
            headers: [
                gateLoopbackHost(port),
                ("Origin", "http://evil.example.com"),
                ("Content-Length", "0"),
            ]))
        #expect(reply.status == 403,
                "\(method) with Origin evil: status \(reply.status), want 403; readErrno=\(reply.readErrno)")
        #expect(!reply.hasHeader("access-control-allow-origin"),
                "\(method) with Origin evil: Access-Control-Allow-Origin must never be emitted")
    }
}
