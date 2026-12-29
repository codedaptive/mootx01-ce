// ARIAProxyBodyCapTests.swift
//
// Four raw-body boundary vectors call MootManager.fetchARIAData(from:cap:session:) via
// @testable import at a 64 KiB seam cap, asserting the 10 MiB production default. They
// pass an ephemeral session with the production redirect delegate and generous timeouts,
// so the cap, not the shared session's 3 s limit, decides each result (S-370).
// They pin cap-1 bytes and exact cap refusals with Content-Length and close-delimited framing.

import Testing
import Foundation
@testable import MootManager
@testable import MootManagerTestSupport

// MARK: - Raw proxy body boundary

@Suite("ARIA proxy — raw body byte cap")
struct ARIAProxyBodyCapTests {
    private let cap = 64 * 1024 // Bound the byte-count fixture; the session does not test a deadline.

    /// Match Rust's i % 251 pattern without relying on a JSON decoder or a uniform payload.
    private func body(count: Int) -> Data {
        Data((0..<count).map { UInt8($0 % 251) })
    }

    private func checkBoundary(framing: RouteUnionFraming, accepts: Bool) async throws {
        let expected = body(count: accepts ? cap - 1 : cap)
        let daemon = try RouteUnionFakeDaemon(routes: [
            "/body": RouteUnionDaemonResponse(status: 200, body: expected, framing: framing),
        ])
        daemon.start()
        defer { daemon.stop() }
        let url = try #require(URL(string: "http://127.0.0.1:\(daemon.port)/body"))
        #expect(MootManager.MAX_PROXY_RESPONSE_BYTES == 10 * 1024 * 1024)
        // The cap is the point here; preserve redirect refusal without racing the
        // production deadline while the test consumes the body byte by byte.
        let config = URLSessionConfiguration.ephemeral
        config.timeoutIntervalForRequest = 60
        config.timeoutIntervalForResource = 60
        let session = URLSession(
            configuration: config, delegate: MootManager.ARIAProxyRedirectDelegate(), delegateQueue: nil)
        defer { session.invalidateAndCancel() }
        if accepts {
            let actual = try await MootManager.fetchARIAData(from: url, cap: cap, session: session)
            // Compare the complete raw Data, but keep a failed diagnostic bounded.
            let bytesMatch = actual == expected
            #expect(bytesMatch, "the complete cap-1 body must be returned byte for byte")
        } else {
            await #expect(throws: MootManager.ARIAProxyError.responseTooLarge) {
                _ = try await MootManager.fetchARIAData(from: url, cap: cap, session: session)
            }
        }
        #expect(daemon.requestedPaths.contains("/body"), "the proxy must reach the fake daemon")
    }

    @Test("V1 Content-Length: cap-1 body is accepted byte for byte")
    func contentLengthAcceptsBodyOneByteUnderCap() async throws {
        try await checkBoundary(framing: .contentLength, accepts: true)
    }

    @Test("V2 close-delimited: cap-1 body is accepted byte for byte")
    func closeDelimitedAcceptsBodyOneByteUnderCap() async throws {
        try await checkBoundary(framing: .closeDelimited, accepts: true)
    }

    @Test("V3 Content-Length: body exactly at cap is refused")
    func contentLengthRefusesBodyAtCap() async throws {
        try await checkBoundary(framing: .contentLength, accepts: false)
    }

    @Test("V4 close-delimited: body exactly at cap is refused")
    func closeDelimitedRefusesBodyAtCap() async throws {
        try await checkBoundary(framing: .closeDelimited, accepts: false)
    }
}
