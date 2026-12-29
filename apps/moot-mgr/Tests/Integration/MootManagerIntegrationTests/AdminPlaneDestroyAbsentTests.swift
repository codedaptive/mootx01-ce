// AdminPlaneDestroyAbsentTests.swift
//
// estate/destroy is not a control verb: both gated surfaces refuse it and the estate stays hosted.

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

// MARK: - estate/destroy is not a control verb (R-13 (MOOT_MGR_SPEC §16, Estate removal))

/// A lifecycle-shaped body built as raw JSON, so it can carry a `confirmName`
/// key that `EstateLifecycleRequest` does not model: the wire shape a client
/// that still sends a destroy body would use.
private func lifecycleBodyJSONWithConfirm(uuid: String, typedName: String) -> String {
    #"{"confirmName":"\#(typedName)","estateUUID":"\#(uuid)"}"#
}

/// Provision one scratch LocusOnly/InMemory estate over the UDS; return its UUID.
private func provisionOverUDS(socketPath: String, name: String) async throws -> String {
    let resp = await udsRoundTripToClose(
        socketPath: socketPath,
        request: "/api/control/estate/provision\t\(adminPlaneProvisionBodyJSON(name: name))\n")
    let result = try JSONDecoder().decode(
        EstateAdminResult.self,
        from: Data(resp.trimmingCharacters(in: .whitespacesAndNewlines).utf8))
    return try #require(result.estateUUID)
}

/// The mount state `/api/estates` reports for `uuid` in the admin section, or
/// nil when the estate is not hosted.
private func hostedMountState(port: UInt16, uuid: String) async throws -> String? {
    let (_, body) = try await integrationLoopbackRequest(port: port, method: "GET", path: "/api/estates")
    let payload = try JSONDecoder().decode(EstatesPayload.self, from: Data(body.utf8))
    return payload.admin?.hosted.first { $0.estateUUID == uuid }?.mountState
}

/// Ruling R-13 (MOOT_MGR_SPEC §16, Estate removal): moot-mgr does not remove estates (see BUG-16
/// (docs/reference/MOOT_MGR_INTERFACE.md)). Both gated surfaces answer
/// `/api/control/estate/destroy` from the default arm of `applyControl`, and
/// the named estate stays hosted with its mount state unchanged.
@Suite("Admin plane — estate/destroy is an unknown verb")
struct AdminPlaneDestroyAbsentTests {

    @Test("estate/destroy over UDS returns unknown control verb; the estate stays mounted")
    func destroyUnknownOverUDS() async throws {
        try await withSharedIntellectusLock {
        let path = integrationTempSocketPath(tag: "mm-ap")
        let (host, port) = try await adminPlaneMakeStartedHost(socketPath: path)
        defer { Task { await host.stop() } }

        let uuid = try await hostTestRow(host.adminHandle(), name: "Kept", kind: .locusOnly, backend: .inMemory)
        // The body names the real estate AND its exact name, so only the
        // absence of the verb can produce a refusal.
        let resp = await udsRoundTrip(
            socketPath: path,
            request: "/api/control/estate/destroy\t\(lifecycleBodyJSONWithConfirm(uuid: uuid, typedName: "Kept"))\n")
        let result = try JSONDecoder().decode(
            ControlResult.self,
            from: Data(resp.trimmingCharacters(in: .whitespacesAndNewlines).utf8))
        #expect(result == ControlResult(ok: false, detail: "unknown control verb"))

        #expect(try await hostedMountState(port: port, uuid: uuid) == "mounted")
        }  // withSharedIntellectusLock
    }

    @Test("estate/destroy over authorized HTTP returns unknown control verb; the estate stays mounted")
    func destroyUnknownOverHTTP() async throws {
        try await withSharedIntellectusLock {
        let path = integrationTempSocketPath(tag: "mm-ap")
        let (host, port) = try await adminPlaneMakeStartedHost(socketPath: path)
        defer { Task { await host.stop() } }

        let uuid = try await hostTestRow(host.adminHandle(), name: "KeptHTTP", kind: .locusOnly, backend: .inMemory)
        let (status, body) = try await integrationLoopbackRequest(
            port: port, method: "POST", path: "/api/control/estate/destroy",
            headers: ["Authorization": "Bearer \(adminPlaneApToken)", "Origin": "http://127.0.0.1:\(port)"],
            body: Data(lifecycleBodyJSONWithConfirm(uuid: uuid, typedName: "KeptHTTP").utf8))
        // Past the gate (not 401/403): the verb itself is refused, ok:false → 400.
        #expect(status == 400)
        let result = try JSONDecoder().decode(ControlResult.self, from: Data(body.utf8))
        #expect(result == ControlResult(ok: false, detail: "unknown control verb"))

        #expect(try await hostedMountState(port: port, uuid: uuid) == "mounted")
        }  // withSharedIntellectusLock
    }

    @Test("quiesce whose body carries a stray confirmName still decodes and succeeds")
    func quiesceIgnoresStrayConfirmName() async throws {
        try await withSharedIntellectusLock {
        let path = integrationTempSocketPath(tag: "mm-ap")
        let (host, port) = try await adminPlaneMakeStartedHost(socketPath: path)
        defer { Task { await host.stop() } }

        let uuid = try await provisionOverUDS(socketPath: path, name: "Stray")
        let resp = await udsRoundTrip(
            socketPath: path,
            request: "/api/control/estate/quiesce\t\(lifecycleBodyJSONWithConfirm(uuid: uuid, typedName: "Stray"))\n")
        let result = try JSONDecoder().decode(
            EstateAdminResult.self,
            from: Data(resp.trimmingCharacters(in: .whitespacesAndNewlines).utf8))
        #expect(result.ok)
        #expect(result.mountState == "quiesced")
        #expect(try await hostedMountState(port: port, uuid: uuid) == "quiesced")
        }  // withSharedIntellectusLock
    }
}
