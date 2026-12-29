// EstatesRouteUnionTestsHelpers.swift
//
// Fixtures and the route harness shared by EstatesRouteUnionTests and
// LatticeRouteProxyTests: a started read API over a real manager, pointed at a
// RouteUnionFakeDaemon, with a local admin that holds row L.

import Testing
import Foundation
@testable import MootManager
@testable import MootManagerTestSupport

// MARK: - Fixtures

/// The 32-character control token. The estates and lattice routes are unauthenticated
/// GETs, so the token only has to satisfy the constructor and enable the control surface.
let unionTestToken = "0123456789abcdef0123456789abcdef"

/// The routed size vectors send 10 MiB plus one body byte to verify refusal and
/// preservation of the local row. ARIAProxyBodyCapTests pins the exact boundary.
private let oversizeBodyBytes = 10 * 1024 * 1024 + 1

/// The lattice answer a healthy daemon gives. It decodes as the proxy's
/// ARIALatticePayload, so a 500 carrying this body differs from a valid answer only by
/// its status code.
let latticeBody = Data(#"{"addresses":[{"code":"540","count":3}]}"#.utf8)

/// A valid daemon admin section (EstateAdminPayload) holding one daemon-only row with
/// dutyState "running". It is encoded with the production type, so the wire keys match
/// what the proxy decodes.
func daemonEstateJSON(uuid: String) throws -> Data {
    try JSONEncoder().encode(EstateAdminPayload(hosted: [
        EstateAdminEntry(
            estateUUID: uuid,
            estateName: "daemon-only",
            kind: "GLK",
            backend: "SQLite",
            mountState: "mounted",
            dutyState: "running"
        )
    ]))
}

/// The daemon body for the size vectors: the section from `daemonEstateJSON`, padded
/// with trailing JSON whitespace to exactly `oversizeBodyBytes`. Whitespace does not
/// change the decoded value, so the padded body still decodes, and a refusal of it can
/// come only from the size rule. The decode check fails the fixture if that stops being
/// true, which would otherwise make the size vectors pass for the wrong reason.
func oversizeDaemonJSON(uuid: String) throws -> Data {
    var body = try daemonEstateJSON(uuid: uuid)
    let padCount = oversizeBodyBytes - body.count
    body.append(contentsOf: String(repeating: " ", count: padCount).utf8)
    let decoded = try JSONDecoder().decode(EstateAdminPayload.self, from: body)
    #expect(decoded.hosted.count == 1, "the oversize fixture must still decode as one row")
    return body
}

func routeUnionJSON(status: Int, body: Data) -> RouteUnionDaemonResponse {
    RouteUnionDaemonResponse(status: status, headers: ["Content-Type": "application/json"], body: body)
}

/// Case-insensitive UUID membership, matching the rule the merge applies.
func hostedContains(_ hosted: [EstateAdminEntry], uuid: String) -> Bool {
    hosted.contains(where: { $0.estateUUID.lowercased() == uuid.lowercased() })
}

// MARK: - Harness

/// A started read API over a real manager, pointed at a fake daemon, with a local admin
/// that holds row L.
struct RouteUnionHarness: Sendable {
    let daemon: RouteUnionFakeDaemon
    let api: HTTPReadAPI
    let port: UInt16
    /// Row L: the local estate that must survive the merge.
    let localUUID: String
}

func makeRouteUnionHarness(
    daemonRoutes: [String: RouteUnionDaemonResponse], includeLocalRow: Bool = true
) async throws -> RouteUnionHarness {
    let daemon = try RouteUnionFakeDaemon(routes: daemonRoutes)
    daemon.start()

    let scratch = FileManager.default.temporaryDirectory
        .appendingPathComponent("moot-mgr-union-\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: scratch, withIntermediateDirectories: true)

    // daemonBase is the per-instance seam. It replaces a process-start read of
    // ARIA_MCP_API_BASE, so this test sets no environment variable.
    let manager = MootManager(
        config: ManagerConfig(
            storeURL: scratch.appendingPathComponent("stats.sqlite", isDirectory: false),
            retentionWindow: 1000
        ),
        daemonBase: "http://127.0.0.1:\(daemon.port)"
    )
    try await manager.start()

    let estatesDir = scratch.appendingPathComponent("estates", isDirectory: true)
    let admin = makeTestAdmin(
        estatesDirectory: estatesDir,
        postureSource: .encrypted,
        keychainService: testEstateKeyService(for: estatesDir))
    let localUUID: String
    if includeLocalRow {
        localUUID = try await hostTestRow(admin, name: "local-row", kind: .glk, backend: .inMemory)
    } else {
        localUUID = ""
    }

    // The same construction and entry point ResidentHost uses: init with the admin,
    // then start(), then read the bound port.
    let api = HTTPReadAPI(
        manager: manager,
        port: 0,
        controlToken: unionTestToken,
        startInstant: Date(timeIntervalSince1970: 1000),
        clock: { Date(timeIntervalSince1970: 2000) },
        admin: admin
    )
    try await api.start()
    let port = await api.boundPort()
    return RouteUnionHarness(daemon: daemon, api: api, port: port, localUUID: localUUID)
}

/// GET /api/estates from the live read API. Returns the decoded payload.
func getEstates(_ h: RouteUnionHarness) async throws -> EstatesPayload {
    let response = try await loopbackHTTP(port: h.port, path: "/api/estates")
    #expect(response.status == 200, "GET /api/estates must answer 200, got \(response.status)")
    return try JSONDecoder().decode(EstatesPayload.self, from: Data(response.body.utf8))
}

/// The shared assertions for a refused daemon row. The route must have asked the daemon,
/// X must be absent, and local row L must still be present.
func expectDaemonRowRefused(_ h: RouteUnionHarness, daemonUUID: String) async throws {
    let payload = try await getEstates(h)
    #expect(h.daemon.requestedPaths.contains("/api/admin/estates"),
            "the route must query the daemon's /api/admin/estates, or X-absent proves nothing")
    let hosted = payload.admin?.hosted ?? []
    #expect(!hostedContains(hosted, uuid: daemonUUID),
            "a refused daemon section must not contribute daemon-hosted X \(daemonUUID)")
    #expect(hostedContains(hosted, uuid: h.localUUID),
            "the local row L must survive a refused daemon section")
}
