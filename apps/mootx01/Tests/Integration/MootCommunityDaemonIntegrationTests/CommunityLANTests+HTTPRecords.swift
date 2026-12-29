// CommunityLANTests+HTTPRecords.swift
//
// HTTP GET /records and /records/{id} with a valid token (CORE-08).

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

    @Test("E8-T6: HTTP GET /records with valid token returns eligible record IDs")
    func httpListEligibleRecords() async throws {
        let scratch = try LANScratch()
        defer { scratch.remove() }

        try scratch.writeLedger([
            ("a", "rec-eligible-a", "normal",   true,  true),
            ("b", "rec-eligible-b", "elevated", true,  true),
            ("c", "rec-ineligible", "secret",   false, false),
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
                Issue.record("start/token failed: \(startResult)"); return
            }

            try await awaitAccepting(accepting.stream)

            let (status, body) = try httpGET(url: "\(endpoint)/records", token: token)
            #expect(status == 200, "expected 200, got \(status)")
            let ids = (try? JSONSerialization.jsonObject(with: body) as? [String]) ?? []
            #expect(ids.contains("rec-eligible-a"))
            #expect(ids.contains("rec-eligible-b"))
            #expect(!ids.contains("rec-ineligible"))
        }
    }

    @Test("E8-T7: HTTP GET /records/{eligibleID} with valid token returns record")
    func httpFetchEligibleRecord() async throws {
        let scratch = try LANScratch()
        defer { scratch.remove() }

        try scratch.writeLedger([
            ("a", "rec-fetch-me", "normal", true, true),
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

            let (status, body) = try httpGET(url: "\(endpoint)/records/rec-fetch-me", token: token)
            #expect(status == 200, "expected 200, got \(status)")
            let obj = (try? JSONSerialization.jsonObject(with: body) as? [String: Any]) ?? [:]
            #expect(obj["recordID"] as? String == "rec-fetch-me")
        }
    }
}
