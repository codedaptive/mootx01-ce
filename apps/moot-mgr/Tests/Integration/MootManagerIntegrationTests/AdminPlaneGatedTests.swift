// AdminPlaneGatedTests.swift
//
// Gated end-to-end checks for admin verbs
// on the control surfaces. This file holds the UDS suite:
//   * provisioning + lifecycle drive a real (scratch InMemory) estate over the
//     UDS control channel, and the result carries the estate UUID + mount state;
//   * the provisioned estate's mount state is reflected in GET /api/estates.
// The same admin verb over HTTP, REJECTED without a token (401) and over a
// cross-origin Origin (403) (admin = privileged write, never ungated), is in
// AdminPlaneHTTPGateTests.swift; estate/destroy is in
// AdminPlaneDestroyAbsentTests.swift. The helpers are in
// AdminPlaneGatedTestsHelpers.swift.
//
// Estates are InMemory under a temp directory. Host identity is ephemeral and
// database-key custody uses in-memory items.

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

// MARK: - Admin verbs over the gated UDS channel

@Suite("Admin plane — gated UDS")
struct AdminPlaneUDSTests {

    @Test("provision over UDS returns ok + estate UUID + mounted, and reflects in /api/estates")
    func provisionOverUDS() async throws {
        try await withSharedIntellectusLock {
        let path = integrationTempSocketPath(tag: "mm-ap")
        let (host, port) = try await adminPlaneMakeStartedHost(socketPath: path)
        defer { Task { await host.stop() } }

        let body = adminPlaneProvisionBodyJSON(name: "ProvUDS")
        let resp = await udsRoundTripToClose(
            socketPath: path,
            request: "/api/control/estate/provision\t\(body)\n")
        #expect(resp.contains("\"ok\":true"))

        let result = try JSONDecoder().decode(
            EstateAdminResult.self,
            from: Data(resp.trimmingCharacters(in: .whitespacesAndNewlines).utf8))
        #expect(result.ok)
        #expect(result.mountState == "mounted")
        let uuid = try #require(result.estateUUID)

        // Reflected in the read plane's Estates view.
        let (status, estatesBody) = try await integrationLoopbackRequest(port: port, method: "GET", path: "/api/estates")
        #expect(status == 200)
        let payload = try JSONDecoder().decode(EstatesPayload.self, from: Data(estatesBody.utf8))
        let admin = try #require(payload.admin)
        #expect(admin.hosted.contains { $0.estateUUID == uuid && $0.mountState == "mounted" })
        }  // withSharedIntellectusLock
    }

    @Test("quiesce over UDS, with mount-state reflection")
    func lifecycleOverUDS() async throws {
        try await withSharedIntellectusLock {
        let path = integrationTempSocketPath(tag: "mm-ap")
        let (host, port) = try await adminPlaneMakeStartedHost(socketPath: path)
        defer { Task { await host.stop() } }

        let provResp = await udsRoundTripToClose(
            socketPath: path,
            request: "/api/control/estate/provision\t\(adminPlaneProvisionBodyJSON(name: "Life"))\n")
        let prov = try JSONDecoder().decode(
            EstateAdminResult.self,
            from: Data(provResp.trimmingCharacters(in: .whitespacesAndNewlines).utf8))
        let uuid = try #require(prov.estateUUID)

        let qBody = try! APIJSON.encode(EstateLifecycleRequest(estateUUID: uuid))
        let qResp = await udsRoundTrip(
            socketPath: path,
            request: "/api/control/estate/quiesce\t\(String(data: qBody, encoding: .utf8)!)\n")
        #expect(qResp.contains("\"mountState\":\"quiesced\""))

        // Reflected in /api/estates.
        let (_, estatesBody) = try await integrationLoopbackRequest(port: port, method: "GET", path: "/api/estates")
        let payload = try JSONDecoder().decode(EstatesPayload.self, from: Data(estatesBody.utf8))
        #expect(payload.admin?.hosted.first { $0.estateUUID == uuid }?.mountState == "quiesced")
        }  // withSharedIntellectusLock
    }

    /// Malformed admin bodies explain their refusal (MOOT_MGR_SPEC line 1209).
    @Test("a malformed provision body over UDS is rejected without crashing")
    func malformedBodyOverUDS() async throws {
        let path = integrationTempSocketPath(tag: "mm-ap")
        let (host, _) = try await adminPlaneMakeStartedHost(socketPath: path)
        defer { Task { await host.stop() } }

        let resp = await udsRoundTrip(
            socketPath: path,
            request: "/api/control/estate/provision\t{\"not\":\"valid\"}\n")
        let result = try JSONDecoder().decode(EstateAdminResult.self, from: Data(resp.utf8))
        #expect(!result.ok)
        #expect(result.detail.hasPrefix("malformed admin request body: "))
    }

    /// Unknown lifecycle targets retain their UUID in the refusal (MOOT_MGR_INTERFACE lines 413–415).
    @Test func lifecycleUnknownEstateDetailText() async throws {
        let path = integrationTempSocketPath(tag: "mm-ap")
        let (host, _) = try await adminPlaneMakeStartedHost(socketPath: path)
        defer { Task { await host.stop() } }
        let uuid = UUID().uuidString
        let body = try APIJSON.encode(EstateLifecycleRequest(estateUUID: uuid))
        let response = await udsRoundTrip(socketPath: path,
            request: "/api/control/estate/quiesce\t\(String(decoding: body, as: UTF8.self))\n")
        let result = try JSONDecoder().decode(EstateAdminResult.self, from: Data(response.utf8))
        #expect(!result.ok)
        #expect(result.detail == "unknown estate '\(uuid)'")
    }
}
