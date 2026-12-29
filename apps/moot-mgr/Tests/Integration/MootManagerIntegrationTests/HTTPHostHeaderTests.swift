// HTTPHostHeaderTests.swift
//
// DNS-rebinding guard: Host header validation over the wire.

import Testing
import Foundation
import ObserverSink
@testable import MootManager
@testable import MootManagerTestSupport

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

struct HTTPHostHeaderTests {

    @Test("GET /api/server with non-loopback Host header returns 421 Misdirected Request")
    func getRouteRejectedOnCrossOriginHost() async throws {
        let (host, port) = try await httpReadAPIMakeStartedHost()
        defer { Task { await host.stop() } }

        // Send GET with a Host header that names a cross-origin domain (simulates
        // what a browser would send when a DNS-rebinding page routes to 127.0.0.1).
        let (status, _) = try await integrationLoopbackRequest(
            port: port, method: "GET", path: "/api/server",
            headers: ["Host": "evil.example.com"])
        #expect(status == 421)
    }

    @Test("GET /api/server with loopback Host header succeeds")
    func getRouteAcceptedOnLoopbackHost() async throws {
        let (host, port) = try await httpReadAPIMakeStartedHost()
        defer { Task { await host.stop() } }

        let (status, _) = try await integrationLoopbackRequest(
            port: port, method: "GET", path: "/api/server",
            headers: ["Host": "127.0.0.1:\(port)"])
        #expect(status == 200)
    }

}
