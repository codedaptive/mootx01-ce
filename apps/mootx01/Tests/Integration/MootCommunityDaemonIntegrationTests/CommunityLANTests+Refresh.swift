// CommunityLANTests+Refresh.swift
//
// refresh_eligibility shows new records, hides newly ineligible ones, and refuses when policy forbids (CORE-08).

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

    @Test("E8-T14: capture new eligible record + refresh_eligibility → visible without restart")
    func refreshMakesNewRecordVisible() async throws {
        let scratch = try LANScratch()
        defer { scratch.remove() }

        // Start with zero eligible records.
        try scratch.writeLedger([
            ("old", "rec-ineligible-old", "secret", false, false),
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

            // Confirm zero eligible before any refresh.
            let beforePolicy = await coord.policy()
            #expect(intField(beforePolicy, "eligibleCount") == 0)

            // Simulate a new capture: update the ledger to add an eligible record.
            try scratch.writeLedger([
                ("old", "rec-ineligible-old", "secret", false, false),
                ("new", "rec-newly-eligible", "normal", true, true),
            ])

            // Refresh eligibility counts — takes effect on live server without restart.
            let refreshResult = await coord.refreshEligibility()
            #expect(discriminator(refreshResult) == "updated", "expected updated, got \(refreshResult)")
            #expect(intField(refreshResult, "eligibleCount") == 1,
                    "eligibleCount should be 1 after refresh, got \(refreshResult)")

            // Verify the live server now serves the new record (ledger is read per-request).
            try await awaitAccepting(accepting.stream)

            let (status, body) = try httpGET(url: "\(endpoint)/records", token: token)
            #expect(status == 200)
            let ids = (try? JSONSerialization.jsonObject(with: body) as? [String]) ?? []
            #expect(ids.contains("rec-newly-eligible"),
                    "newly eligible record should appear after refresh, ids=\(ids)")
        }
    }

    @Test("E8-T15: record made ineligible after ledger update disappears after refresh")
    func ineligibleAfterRefreshDisappears() async throws {
        let scratch = try LANScratch()
        defer { scratch.remove() }

        // Start with one eligible record.
        try scratch.writeLedger([
            ("a", "rec-will-be-gone", "normal", true, true),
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

            // Before: record is visible in listing.
            try await awaitAccepting(accepting.stream)

            let (_, beforeBody) = try httpGET(url: "\(endpoint)/records", token: token)
            let beforeIds = (try? JSONSerialization.jsonObject(with: beforeBody) as? [String]) ?? []
            #expect(beforeIds.contains("rec-will-be-gone"))

            // Make the record ineligible by raising its sensitivity.
            try scratch.writeLedger([
                ("a", "rec-will-be-gone", "restricted", true, true),
            ])

            // Refresh — eligibility change takes effect immediately on the live server.
            let refreshResult = await coord.refreshEligibility()
            #expect(discriminator(refreshResult) == "updated")
            #expect(intField(refreshResult, "eligibleCount") == 0)

            // Listing: record must not appear.
            let (after, afterBody) = try httpGET(url: "\(endpoint)/records", token: token)
            #expect(after == 200)
            let afterIds = (try? JSONSerialization.jsonObject(with: afterBody) as? [String]) ?? []
            #expect(!afterIds.contains("rec-will-be-gone"),
                    "record should not appear after becoming ineligible, ids=\(afterIds)")

            // Direct fetch: ineligible → same 404 as unknown (no information leakage).
            let (directStatus, _) = try httpGET(url: "\(endpoint)/records/rec-will-be-gone", token: token)
            #expect(directStatus == 404, "direct fetch of now-ineligible record should return 404")
        }
    }

    @Test("E8-T21: lan_refresh_eligibility returns refused when policyForbidsRefresh=true")
    func refreshRefusedWhenForbidden() async throws {
        let scratch = try LANScratch()
        defer { scratch.remove() }

        let coord = scratch.makeCoordinator()
        await coord.enablePolicyForbidsRefresh()

        let result = await coord.refreshEligibility()
        #expect(discriminator(result) == "refused", "expected refused, got \(result)")
        #expect(stringField(result, "reason") == "lan-policy-forbidden",
                "reason should be lan-policy-forbidden, got \(result)")
    }
}
