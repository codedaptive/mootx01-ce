// EstatesRouteUnionTests.swift
//
// The R-190 total proxy deadline: MootManager.fetchARIAData(from:) against a fake
// daemon that trickles twelve header lines or twelve body bytes 400 ms apart, so the
// 3 s idle timeout never fires and only the 3 s total deadline can end the read.
//
// These are validation tests: each asserts a measured elapsed time against a target
// (at least 2900 ms before the refusal), so the result is a timing measurement, not
// an outcome alone. They twin the Rust total_deadline_refuses_* tests (R-14).
//
// They use RouteUnionFakeDaemon from MootManagerTestSupport, the same fake daemon the
// integration target's EstatesRouteUnionTests.swift uses.

import Testing
import Foundation
@testable import MootManager
@testable import MootManagerTestSupport

// MARK: - Total proxy deadline

@Suite("ARIA proxy — R-190 total deadline")
struct ARIAProxyDeadlineTests {
    private func checkTrickle(_ trickle: RouteUnionTrickle, name: String) async throws {
        let daemon = try RouteUnionFakeDaemon(routes: [
            "/trickle": RouteUnionDaemonResponse(status: 200, trickle: trickle),
        ])
        daemon.start()
        defer { daemon.stop() }
        let url = try #require(URL(string: "http://127.0.0.1:\(daemon.port)/trickle"))
        let clock = ContinuousClock()
        let start = clock.now
        var result: Data?
        var failure: (any Error)?
        do {
            result = try await MootManager.fetchARIAData(from: url)
        } catch {
            failure = error
        }
        let elapsed = start.duration(to: clock.now)
        // Capture and assert before shutdown/join: cleanup is not client latency.
        print("R-190 \(name): elapsed=\(elapsed), result=\(result.map { String(decoding: $0, as: UTF8.self) } ?? "nil"), error=\(failure.map { String(describing: $0) } ?? "nil")")
        #expect(result == nil, "R-190: a 4.8s trickle must exhaust the total 3s budget")
        // A fragment arrives every 400 ms, so the 3 s idle (request) timeout cannot fire;
        // a timeout here is the 3 s total (resource) deadline, which cannot end the read
        // before 3 s. 100 ms covers granularity between the session's timer and this clock.
        #expect((failure as? URLError)?.code == .timedOut,
                "R-190: the refusal must be the session's deadline, not \(failure.map { String(describing: $0) } ?? "success")")
        #expect(elapsed >= .milliseconds(2900), "R-190: the total deadline cannot fire before its 3s budget")
        #expect(daemon.requestedPaths.contains("/trickle"), "the real proxy must reach the daemon")
    }

    @Test("R-190: total deadline refuses twelve header lines paced at 400ms")
    func totalDeadlineRefusesHeaderTrickle() async throws {
        try await checkTrickle(.headers, name: "totalDeadlineRefusesHeaderTrickle")
    }

    @Test("R-190: total deadline refuses twelve close-delimited body bytes paced at 400ms")
    func totalDeadlineRefusesBodyTrickle() async throws {
        try await checkTrickle(.body, name: "totalDeadlineRefusesBodyTrickle")
    }
}
