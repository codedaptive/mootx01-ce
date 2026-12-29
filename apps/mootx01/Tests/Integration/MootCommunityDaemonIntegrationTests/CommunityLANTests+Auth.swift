// CommunityLANTests+Auth.swift
//
// Missing, wrong and expired tokens are refused over HTTP (CORE-08).

import Testing
import Foundation
@testable import MootCommunityDaemon
import AriaMCP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension CommunityLANTests {

    @Test("E8-T11: HTTP GET with no token returns 401 unauthorized")
    func noTokenReturns401() async throws {
        let scratch = try LANScratch()
        defer { scratch.remove() }

        try scratch.writeLedger([("a", "rec-a", "normal", true, true)])

        let coord = scratch.makeCoordinator()
        try await withLANCoordinator(coord) {
            let accepting = AsyncStream<Void>.makeStream()
            defer { accepting.continuation.finish() }
            await coord._setTestAcceptingSignal { accepting.continuation.yield() }
            let startResult = await coord.start()

            guard discriminator(startResult) == "started",
                  let endpoint = stringField(startResult, "endpoint") else {
                Issue.record("start failed"); return
            }

            try await awaitAccepting(accepting.stream)

            let (status, _) = try httpGET(url: "\(endpoint)/records", token: nil)
            #expect(status == 401, "no token should return 401, got \(status)")
        }
    }

    @Test("E8-T12: HTTP GET with wrong token returns 401 unauthorized")
    func wrongTokenReturns401() async throws {
        let scratch = try LANScratch()
        defer { scratch.remove() }

        try scratch.writeLedger([("a", "rec-a", "normal", true, true)])

        let coord = scratch.makeCoordinator()
        try await withLANCoordinator(coord) {
            let accepting = AsyncStream<Void>.makeStream()
            defer { accepting.continuation.finish() }
            await coord._setTestAcceptingSignal { accepting.continuation.yield() }
            let startResult = await coord.start()

            guard discriminator(startResult) == "started",
                  let endpoint = stringField(startResult, "endpoint") else {
                Issue.record("start failed"); return
            }

            try await awaitAccepting(accepting.stream)

            let (status, _) = try httpGET(url: "\(endpoint)/records", token: "wrong-\(UUID())")
            #expect(status == 401, "wrong token should return 401, got \(status)")
        }
    }

    @Test("E8-T13: expired credential returns lan-credential-expired distinguishable error")
    func expiredCredentialDistinguishable() async throws {
        let scratch = try LANScratch()
        defer { scratch.remove() }

        try scratch.writeLedger([("a", "rec-a", "normal", true, true)])

        let coord = scratch.makeCoordinator()
        try await withLANCoordinator(coord) {
            let accepting = AsyncStream<Void>.makeStream()
            defer { accepting.continuation.finish() }
            await coord._setTestAcceptingSignal { accepting.continuation.yield() }
            // A one-millisecond validity keeps the expiry observation brief.
            await coord.setTokenValidity(seconds: 0.001)

            let startResult = await coord.start()

            guard discriminator(startResult) == "started",
                  let endpoint = stringField(startResult, "endpoint"),
                  let token = await coord.testToken() else {
                Issue.record("start/token failed"); return
            }

            // Status determines readiness; the deadline only bounds a failed expiry.
            let deadline = ContinuousClock.now.advanced(by: .seconds(5))
            while stringField(await coord.status(), "authentication") != "expired" {
                guard ContinuousClock.now < deadline else {
                    Issue.record("credential did not expire within 5 seconds")
                    break
                }
                await Task.yield()
            }

            try await awaitAccepting(accepting.stream)

            let (status, body) = try httpGET(url: "\(endpoint)/records", token: token)
            #expect(status == 401, "expired token should return 401, got \(status)")
            let bodyStr = String(data: body, encoding: .utf8) ?? ""
            #expect(bodyStr.contains("lan-credential-expired"),
                    "body should contain 'lan-credential-expired', got: \(bodyStr)")

            // Status shows authentication: expired.
            let statusResult = await coord.status()
            #expect(stringField(statusResult, "authentication") == "expired",
                    "status authentication should be expired, got \(statusResult)")
        }
    }
}
