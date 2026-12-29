// AdminPlaneHTTPGateTests.swift
//
// Admin verbs are gated over HTTP (privileged write): 401 without a token, 403 cross-origin.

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

// MARK: - Admin verbs are gated over HTTP (privileged write)

@Suite("Admin plane — HTTP gate")
struct AdminPlaneHTTPGateTests {

    @Test("provision over HTTP without a token is rejected 401 (no estate created)")
    func provisionUngatedRejected() async throws {
        let path = integrationTempSocketPath(tag: "mm-ap")
        let (host, port) = try await adminPlaneMakeStartedHost(socketPath: path)
        defer { Task { await host.stop() } }

        let rejectedName = "ShouldNotExist-\(UUID().uuidString)"
        let (status, _) = try await integrationLoopbackRequest(
            port: port, method: "POST", path: "/api/control/estate/provision",
            body: Data(adminPlaneProvisionBodyJSON(name: rejectedName).utf8))
        #expect(status == 401)

        // The host has no local estates and its daemon endpoint is closed, so
        // the rejected provision must leave the entire admin section empty.
        let (_, estatesBody) = try await integrationLoopbackRequest(port: port, method: "GET", path: "/api/estates")
        let payload = try JSONDecoder().decode(EstatesPayload.self, from: Data(estatesBody.utf8))
        let admin = try #require(payload.admin)
        #expect(admin.hosted.isEmpty)
    }

    @Test("provision over HTTP with a cross-origin Origin is rejected 403")
    func provisionCrossOriginRejected() async throws {
        let path = integrationTempSocketPath(tag: "mm-ap")
        let (host, port) = try await adminPlaneMakeStartedHost(socketPath: path)
        defer { Task { await host.stop() } }

        // Origin check runs before the token, so even a valid token is rejected.
        let (status, _) = try await integrationLoopbackRequest(
            port: port, method: "POST", path: "/api/control/estate/provision",
            headers: ["Authorization": "Bearer \(adminPlaneApToken)", "Origin": "http://evil.example.com"],
            body: Data(adminPlaneProvisionBodyJSON(name: "X").utf8))
        #expect(status == 403)
    }

    @Test("provision over HTTP with a valid token + loopback Origin succeeds")
    func provisionGatedSucceeds() async throws {
        try await withSharedIntellectusLock {
        let path = integrationTempSocketPath(tag: "mm-ap")
        let (host, port) = try await adminPlaneMakeStartedHost(socketPath: path)
        defer { Task { await host.stop() } }

        let (status, body) = try await integrationLoopbackRequest(
            port: port, method: "POST", path: "/api/control/estate/provision",
            headers: ["Authorization": "Bearer \(adminPlaneApToken)", "Origin": "http://127.0.0.1:\(port)"],
            body: Data(adminPlaneProvisionBodyJSON(name: "GatedOK").utf8))
        #expect(status == 200)
        let result = try JSONDecoder().decode(EstateAdminResult.self, from: Data(body.utf8))
        #expect(result.ok)
        #expect(result.estateUUID != nil)
        }  // withSharedIntellectusLock
    }
}
