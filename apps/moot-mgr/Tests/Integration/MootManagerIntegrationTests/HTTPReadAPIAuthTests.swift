// HTTPReadAPIAuthTests.swift
//
// The HTTP control surface rejects a missing, short or bad bearer token (401) and a
// cross-origin Origin (403), over a real loopback connection.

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

// MARK: - Auth / security

struct HTTPReadAPIAuthTests {

    @Test("POST control without a token is rejected 401")
    func controlMissingTokenRejected() async throws {
        let (host, port) = try await httpReadAPIMakeStartedHost()
        defer { Task { await host.stop() } }
        let (status, _) = try await integrationLoopbackRequest(
            port: port, method: "POST", path: "/api/control/monitoring/on")
        #expect(status == 401)
    }

    @Test("POST control with a short token is rejected 401")
    func controlShortTokenRejected() async throws {
        let (host, port) = try await httpReadAPIMakeStartedHost()
        defer { Task { await host.stop() } }
        let (status, _) = try await integrationLoopbackRequest(
            port: port, method: "POST", path: "/api/control/monitoring/on",
            headers: ["Authorization": "Bearer short"])
        #expect(status == 401)
    }

    @Test("POST control with a bad token is rejected 401")
    func controlBadTokenRejected() async throws {
        let (host, port) = try await httpReadAPIMakeStartedHost()
        defer { Task { await host.stop() } }
        let bad = String(repeating: "x", count: httpReadAPITestToken.count)
        let (status, _) = try await integrationLoopbackRequest(
            port: port, method: "POST", path: "/api/control/monitoring/on",
            headers: ["Authorization": "Bearer \(bad)"])
        #expect(status == 401)
    }

    @Test("POST control with a cross-origin Origin is rejected 403")
    func controlCrossOriginRejected() async throws {
        let (host, port) = try await httpReadAPIMakeStartedHost()
        defer { Task { await host.stop() } }
        // Origin check runs BEFORE the token check, so even a valid token is
        // rejected when the Origin is cross-origin (CSRF guard).
        let (status, _) = try await integrationLoopbackRequest(
            port: port, method: "POST", path: "/api/control/monitoring/on",
            headers: ["Authorization": "Bearer \(httpReadAPITestToken)", "Origin": "http://evil.example.com"])
        #expect(status == 403)
    }

    @Test("POST control with a valid token + loopback Origin enables monitoring")
    func controlValidTokenApplies() async throws {
        let (host, port) = try await httpReadAPIMakeStartedHost()
        defer { Task { await host.stop() } }

        let (status, body) = try await integrationLoopbackRequest(
            port: port, method: "POST", path: "/api/control/monitoring/on",
            headers: ["Authorization": "Bearer \(httpReadAPITestToken)",
                      "Origin": "http://127.0.0.1:\(port)"])
        #expect(status == 200)
        #expect(body.contains("ON"))

        // Reflected in /api/config.
        let (_, cfgBody) = try await integrationLoopbackRequest(port: port, method: "GET", path: "/api/config")
        let cfg = try JSONDecoder().decode(ConfigPayload.self, from: Data(cfgBody.utf8))
        #expect(cfg.monitoringEnabled == true)
    }
}
