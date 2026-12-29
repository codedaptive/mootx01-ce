// LatticeRouteProxyTests.swift
//
// GET /api/lattice answers the pending shape when its daemon proxy fails, and passes
// a successful daemon answer through.

import Testing
import Foundation
@testable import MootManager
@testable import MootManagerTestSupport

// MARK: - Lattice route vectors

@Suite("GET /api/lattice — daemon proxy refusal")
struct LatticeRouteProxyTests {

    // V5 defends the lattice failure shape. The daemon answers 500 with a body that would
    // decode as a valid lattice answer. The status gate refuses that body, and
    // MootManager.latticePayload() catches the failure: no addresses, pending true.
    // Removing the status gate would return the address and fail this vector.
    @Test("V5 lattice: a 500 daemon section answers the pending empty shape")
    func v5FailingLatticeStatusAnswersPendingEmpty() async throws {
        let h = try await makeRouteUnionHarness(daemonRoutes: [
            "/api/lattice": routeUnionJSON(status: 500, body: latticeBody),
        ], includeLocalRow: false)
        defer { h.daemon.stop(); Task { await h.api.stop() } }

        let response = try await loopbackHTTP(port: h.port, path: "/api/lattice")
        #expect(response.status == 200, "GET /api/lattice must answer 200, got \(response.status)")
        #expect(h.daemon.requestedPaths.contains("/api/lattice"),
                "the route must query the daemon's /api/lattice, or the pending shape proves nothing")
        let lattice = try JSONDecoder().decode(LatticeSnapshotPayload.self, from: Data(response.body.utf8))
        #expect(lattice == LatticeSnapshotPayload(addresses: [], pending: true),
                "a failed lattice proxy must answer addresses [] and pending true, got \(lattice)")
    }

    // V6 is a control. A 200 lattice body passes through: one row, code 540, count 3,
    // pending false. It is green on the current code. It goes red if a status fix
    // over-refuses successful responses.
    @Test("V6 lattice: a 200 daemon section passes through (control)")
    func v6SuccessfulLatticePassesThrough() async throws {
        let h = try await makeRouteUnionHarness(daemonRoutes: [
            "/api/lattice": routeUnionJSON(status: 200, body: latticeBody),
        ], includeLocalRow: false)
        defer { h.daemon.stop(); Task { await h.api.stop() } }

        let response = try await loopbackHTTP(port: h.port, path: "/api/lattice")
        #expect(response.status == 200, "GET /api/lattice must answer 200, got \(response.status)")
        #expect(h.daemon.requestedPaths.contains("/api/lattice"),
                "the route must query the daemon's /api/lattice")
        let lattice = try JSONDecoder().decode(LatticeSnapshotPayload.self, from: Data(response.body.utf8))
        #expect(lattice.pending == false, "a successful lattice proxy must not report pending")
        #expect(lattice.addresses.map(\.code) == ["540"],
                "the daemon's code 540 must pass through, got \(lattice.addresses.map(\.code))")
        #expect(lattice.addresses.first?.count == 3, "the daemon's count 3 must pass through")
    }
}
