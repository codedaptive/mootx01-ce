// Test file over 150 lines: one suite, kept whole (small-files rule 4 allows tests to 300).
// EstatesRouteUnionTests.swift
//
// GET /api/estates carries the daemon's hosted estates in its `admin` section.
//
// Five route vectors cover union, status, redirects, and cap+1 refusal (Content-Length
// and close-delimited). They drive the real HTTPReadAPI over TCP, with a real
// MootManager and EstateAdmin, through the same start() entry point ResidentHost
// uses. The local admin holds row L so both sides of the union are observable.
// These vectors inject the daemon base through MootManager(config:daemonBase:).
// One additional test, proxiedRoutesReachDaemonBaseField, starts a full
// ResidentHost with ResidentHostConfig(daemonBase:) and checks that /api/estates
// (daemon path /api/admin/estates) and /api/lattice reach the configured fake daemon;
// no test sets ARIA_MCP_API_BASE or races on process environment.
// It twins the Rust test proxied_routes_reach_daemon_base_field (R-14: tests pair across
// ports by name). The Rust-only environment-rule test has no Swift twin (BUG-3).
//
// The GET /api/lattice vectors are in LatticeRouteProxyTests.swift, and the raw-body
// boundary vectors are in ARIAProxyBodyCapTests.swift.
//
// All vectors use RouteUnionFakeDaemon (MootManagerTestSupport's
// RouteUnionFakeDaemon.swift), a loopback server with canned responses per path
// that logs each request path. The R-190 total-deadline suite, which uses the same
// fake daemon, is in the validation target. Every "X absent" assertion first checks
// that the route asked the daemon; otherwise a route that never fetched would
// pass for the wrong reason.

import Testing
import Foundation
@testable import MootManager
@testable import MootManagerTestSupport

// MARK: - Estates route vectors

@Suite("GET /api/estates — admin union and daemon proxy refusal")
struct EstatesRouteUnionTests {

    @Test("proxied routes reach the daemon base field")
    func proxiedRoutesReachDaemonBaseField() async throws {
        let daemon = try RouteUnionFakeDaemon(routes: [
            "/api/admin/estates": routeUnionJSON(status: 200, body: Data(#"{"hosted":[]}"#.utf8)),
            "/api/lattice": routeUnionJSON(status: 200, body: latticeBody),
        ])
        daemon.start()
        defer { daemon.stop() }

        let scratch = FileManager.default.temporaryDirectory
            .appendingPathComponent("moot-mgr-daemon-base-\(UUID().uuidString)", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: scratch) }
        let hostEstates = scratch.appendingPathComponent("estates", isDirectory: true)
        let host = makeTestHost(config: ResidentHostConfig(
            manager: ManagerConfig(storeURL: scratch.appendingPathComponent("stats.sqlite")),
            httpPort: 0,
            controlToken: unionTestToken,
            controlSocketPath: "/tmp/mm-base-\(UUID().uuidString.prefix(8)).sock",
            estatesDirectory: hostEstates,
            daemonBase: "http://127.0.0.1:\(daemon.port)",
            estateKeyService: testEstateKeyService(for: hostEstates),
            postureSource: .defaultEstate
        ))
        do {
            try await startTestHost(host)
            let port = await host.boundHTTPPort()
            let estates = try await loopbackHTTP(port: port, path: "/api/estates")
            let lattice = try await loopbackHTTP(port: port, path: "/api/lattice")
            #expect(estates.status == 200)
            #expect(lattice.status == 200)
            #expect(daemon.requestedPaths.contains("/api/admin/estates"),
                    "the resident host must send the estates proxy to its configured daemon")
            #expect(daemon.requestedPaths.contains("/api/lattice"),
                    "the resident host must send the lattice proxy to its configured daemon")
        } catch {
            await host.stop()
            throw error
        }
        await host.stop()
    }

    // V1 defends the union. A 200 daemon section with X must add X beside local row L.
    // Replacing `EstateAdminPayload.merged(local:daemon:)` in GET /api/estates
    // with `await self.admin?.payload() ?? base.admin` drops the daemon section whenever
    // a local admin exists, so X goes absent and this test goes red. The dutyState check
    // pins that the daemon row crosses the merge whole, not as a UUID-only stub.
    // This vector is a green control on the current code.
    @Test("V1 union: a 200 daemon section unions X beside local L")
    func v1DaemonSectionUnionsBesideLocalRow() async throws {
        let daemonUUID = UUID().uuidString
        let body = try daemonEstateJSON(uuid: daemonUUID)
        let h = try await makeRouteUnionHarness(daemonRoutes: [
            "/api/admin/estates": routeUnionJSON(status: 200, body: body),
        ])
        defer { h.daemon.stop(); Task { await h.api.stop() } }

        let payload = try await getEstates(h)
        #expect(h.daemon.requestedPaths.contains("/api/admin/estates"),
                "the route must query the daemon's /api/admin/estates")
        let hosted = payload.admin?.hosted ?? []
        #expect(hostedContains(hosted, uuid: daemonUUID),
                "admin.hosted must carry the daemon-hosted estate \(daemonUUID)")
        #expect(hostedContains(hosted, uuid: h.localUUID),
                "admin.hosted must keep the local row L \(h.localUUID)")
        let row = hosted.first(where: { $0.estateUUID.lowercased() == daemonUUID.lowercased() })
        #expect(row?.dutyState == "running",
                "the daemon-hosted row must carry dutyState from the daemon")
    }

    // V2 defends the status gate. The daemon answers 500 with a body that would decode.
    // Only the status separates a refusal from a success. A proxy that ignores
    // status merges the body anyway, so X is present and this test goes red if
    // the non-200 refusal rule is removed.
    @Test("V2 status: a 500 daemon section is refused; X absent, L present")
    func v2FailingDaemonStatusIsRefused() async throws {
        let daemonUUID = UUID().uuidString
        let body = try daemonEstateJSON(uuid: daemonUUID)
        let h = try await makeRouteUnionHarness(daemonRoutes: [
            "/api/admin/estates": routeUnionJSON(status: 500, body: body),
        ])
        defer { h.daemon.stop(); Task { await h.api.stop() } }

        try await expectDaemonRowRefused(h, daemonUUID: daemonUUID)
    }

    // V3 defends the redirect rule. The daemon answers 302 to /redirected, and
    // /redirected serves a valid section containing X. A proxy that follows the redirect
    // merges X. The proxy refuses 3xx and leaves X out. Restoring URLSession's default
    // redirect following makes this test go red. The vector does not assert whether
    // /redirected was requested. It asserts only the observable answer, X absent.
    @Test("V3 redirect: a 302 daemon section is refused, not followed; X absent, L present")
    func v3DaemonRedirectIsRefused() async throws {
        let daemonUUID = UUID().uuidString
        let body = try daemonEstateJSON(uuid: daemonUUID)
        let h = try await makeRouteUnionHarness(daemonRoutes: [
            "/api/admin/estates": RouteUnionDaemonResponse(status: 302, headers: ["Location": "/redirected"]),
            "/redirected": routeUnionJSON(status: 200, body: body),
        ])
        defer { h.daemon.stop(); Task { await h.api.stop() } }

        try await expectDaemonRowRefused(h, daemonUUID: daemonUUID)
    }

    // V4 checks routed refusal above the size cap. The daemon sends 200 with a valid
    // section padded to 10 MiB + 1 body byte, with Content-Length. The proxy refuses it
    // and preserves local row L. The fixture decode check in oversizeDaemonJSON ensures
    // valid JSON, so decoding is not the reason for refusal. ARIAProxyBodyCapTests
    // separately pins acceptance at cap-1 and refusal at cap.
    @Test("V4 size: a 10 MiB + 1 byte daemon body with Content-Length is refused; X absent, L present")
    func v4OversizeDaemonBodyWithContentLengthIsRefused() async throws {
        let daemonUUID = UUID().uuidString
        let body = try oversizeDaemonJSON(uuid: daemonUUID)
        let h = try await makeRouteUnionHarness(daemonRoutes: [
            "/api/admin/estates": routeUnionJSON(status: 200, body: body),
        ])
        defer { h.daemon.stop(); Task { await h.api.stop() } }

        try await expectDaemonRowRefused(h, daemonUUID: daemonUUID)
    }

    // V4b checks the same routed refusal for a 10 MiB + 1 byte close-delimited body.
    // Without Content-Length, the proxy must count body bytes as they arrive. A check
    // of only the Content-Length header fails this vector. Local row L must survive.
    @Test("V4b size: a 10 MiB + 1 byte close-delimited daemon body is refused; X absent, L present")
    func v4bOversizeDaemonBodyWithoutContentLengthIsRefused() async throws {
        let daemonUUID = UUID().uuidString
        let body = try oversizeDaemonJSON(uuid: daemonUUID)
        let h = try await makeRouteUnionHarness(daemonRoutes: [
            "/api/admin/estates": RouteUnionDaemonResponse(
                status: 200,
                headers: ["Content-Type": "application/json"],
                body: body,
                framing: .closeDelimited
            ),
        ])
        defer { h.daemon.stop(); Task { await h.api.stop() } }

        try await expectDaemonRowRefused(h, daemonUUID: daemonUUID)
    }
}
