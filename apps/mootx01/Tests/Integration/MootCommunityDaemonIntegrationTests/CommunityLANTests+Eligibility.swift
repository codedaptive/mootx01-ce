// CommunityLANTests+Eligibility.swift
//
// Ineligible records (sensitivity, exportEligible, lanEligible) answer 404 over HTTP (CORE-08).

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

    @Test("E8-T8: HTTP GET ineligible record (restricted sensitivity) returns 404")
    func ineligibleBySensitivity() async throws {
        let scratch = try LANScratch()
        defer { scratch.remove() }

        try scratch.writeLedger([
            ("r", "rec-restricted", "restricted", true, true),
        ])

        let coord = scratch.makeCoordinator()
        try await withLANCoordinator(coord) {
            let accepting = AsyncStream<Void>.makeStream()
            defer { accepting.continuation.finish() }
            await coord._setTestAcceptingSignal { accepting.continuation.yield() }
            let startResult = await coord.start()

            guard discriminator(startResult) == "started",
                  let endpoint = stringField(startResult, "endpoint"),
                  let token = await coord.testToken() else {
                Issue.record("start/token failed"); return
            }

            // By direct recordID.
            try await awaitAccepting(accepting.stream)

            let (statusDirect, _) = try httpGET(url: "\(endpoint)/records/rec-restricted", token: token)
            #expect(statusDirect == 404, "ineligible record by ID should return 404, got \(statusDirect)")

            // By listing — must not appear.
            let (_, listBody) = try httpGET(url: "\(endpoint)/records", token: token)
            let ids = (try? JSONSerialization.jsonObject(with: listBody) as? [String]) ?? []
            #expect(!ids.contains("rec-restricted"), "ineligible record must not appear in listing")
        }
    }

    @Test("E8-T9: HTTP GET ineligible record (exportEligible=false) returns 404")
    func ineligibleByExport() async throws {
        let scratch = try LANScratch()
        defer { scratch.remove() }

        try scratch.writeLedger([
            ("e", "rec-no-export", "normal", false, true),
        ])

        let coord = scratch.makeCoordinator()
        try await withLANCoordinator(coord) {
            let accepting = AsyncStream<Void>.makeStream()
            defer { accepting.continuation.finish() }
            await coord._setTestAcceptingSignal { accepting.continuation.yield() }
            let startResult = await coord.start()

            guard discriminator(startResult) == "started",
                  let endpoint = stringField(startResult, "endpoint"),
                  let token = await coord.testToken() else {
                Issue.record("start/token failed"); return
            }

            try await awaitAccepting(accepting.stream)

            let (status, _) = try httpGET(url: "\(endpoint)/records/rec-no-export", token: token)
            #expect(status == 404, "exportEligible=false record should return 404, got \(status)")
        }
    }

    @Test("E8-T10: HTTP GET ineligible record (lanEligible=false) returns 404")
    func ineligibleByLAN() async throws {
        let scratch = try LANScratch()
        defer { scratch.remove() }

        try scratch.writeLedger([
            ("l", "rec-no-lan", "normal", true, false),
        ])

        let coord = scratch.makeCoordinator()
        try await withLANCoordinator(coord) {
            let accepting = AsyncStream<Void>.makeStream()
            defer { accepting.continuation.finish() }
            await coord._setTestAcceptingSignal { accepting.continuation.yield() }
            let startResult = await coord.start()

            guard discriminator(startResult) == "started",
                  let endpoint = stringField(startResult, "endpoint"),
                  let token = await coord.testToken() else {
                Issue.record("start/token failed"); return
            }

            try await awaitAccepting(accepting.stream)

            let (statusDirect, _) = try httpGET(url: "\(endpoint)/records/rec-no-lan", token: token)
            #expect(statusDirect == 404, "lanEligible=false by ID should return 404, got \(statusDirect)")

            let (_, listBody) = try httpGET(url: "\(endpoint)/records", token: token)
            let ids = (try? JSONSerialization.jsonObject(with: listBody) as? [String]) ?? []
            #expect(!ids.contains("rec-no-lan"), "lanEligible=false must not appear in listing")
        }
    }
}
