// UtilityTierTests+ProposeContradictions.swift: the moot_propose_contradictions success
// envelope through tools/call: released schema, expiry stamp, request order and statuses.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import SynapseKit
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

extension UtilityTierTests {

    /// The success envelope of `moot_propose_contradictions`, reached through
    /// tools/call, validates against the released outputSchema. Its data carries
    /// exactly the released keys (`expires_at`, `candidates`) and no echoed reference.
    @Test func proposeSuccessEnvelopeMatchesReleasedSchemaThroughToolsCall() async throws {
        let (kit, handle) = try await makeProposeEstate(owner: "propose-envelope")
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = makeProposeDispatcher(kit, handle)
        let hunt = try await runProposeHunt(dispatcher)
        let requested = [hunt.candidateIDs[1], hunt.candidateIDs[0]]

        let result = try await runPropose(
            dispatcher, analysisRef: hunt.ref, candidateIDs: requested)

        #expect(result.objectValue?["isError"] == .bool(false), "propose must succeed; got \(result)")
        try expectProposeEnvelopeConforms(result, path: "propose")

        let body = try #require(data(of: result), "propose must return structuredContent.data")
        #expect(Set(body.keys) == ["expires_at", "candidates"],
                "propose data must carry exactly the released keys; got \(body.keys.sorted())")
        #expect(body["analysis_ref"] == nil, "the supplied analysis reference must not be echoed")
        #expect(body["expires_at"] == .string(Self.huntExpiryWholeSeconds),
                "expires_at must be the hunt's expiry in whole UTC seconds")

        let rows = proposalRows(result)
        #expect(rows.count == 2, "one row per selected candidate; got \(rows.count)")
        #expect(rows.allSatisfy { $0["candidate_id"] == nil }, "candidate IDs must not be echoed")
        #expect(rowStatuses(rows) == ["created", "created"], "a first proposal is created")
        for (index, row) in rows.enumerated() {
            expectRowShape(row, path: "candidates[\(index)]")
        }
    }

    /// The hunt stamps its expiry at the base instant plus the 600 s lifetime, floored
    /// to whole seconds. A propose that runs a second later must report that same
    /// stamp. It is copied from the cached hunt: not recomputed from the propose
    /// instant, and not rounded.
    @Test func proposeExpiryIsTheHuntStampAtALaterFractionalInstantThroughToolsCall() async throws {
        let (kit, handle) = try await makeProposeEstate(owner: "propose-expiry")
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = makeProposeDispatcher(kit, handle)
        let hunt = try await runProposeHunt(dispatcher)
        #expect(hunt.expiresAt == Self.huntExpiryWholeSeconds,
                "the hunt must stamp base + 600 s, floored; got \(String(describing: hunt.expiresAt))")

        // The propose is the dispatcher's second clock read: base + 1 s.
        let result = try await runPropose(
            dispatcher, analysisRef: hunt.ref, candidateIDs: [hunt.candidateIDs[0]])
        try expectProposeEnvelopeConforms(result, path: "propose")

        let body = try #require(data(of: result), "propose must return structuredContent.data")
        #expect(body["analysis_ref"] == nil, "the supplied analysis reference must not be echoed")
        #expect(body["expires_at"] == .string(Self.huntExpiryWholeSeconds),
                "propose at base + 1 s must report the hunt's expiry, not base + 1 s + 600 s (22:23:21Z) and not a rounded value")
        #expect(body["expires_at"] == .string(hunt.expiresAt ?? "(absent)"),
                "propose expires_at must equal the hunt expires_at")
    }

    /// Rows follow the request order, not the hunt order. The first proposal creates
    /// one tunnel per selected pair. A repeat finds both live proposals: each keeps its
    /// tunnel_id, lifecycle and status `existing`, in the same request order.
    @Test func proposeCandidatesKeepRequestOrderIDsAndStatusesThroughToolsCall() async throws {
        let (kit, handle) = try await makeProposeEstate(owner: "propose-order")
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = makeProposeDispatcher(kit, handle)
        let hunt = try await runProposeHunt(dispatcher)
        // Reverse the hunt order, so the request order cannot be mistaken for the hunt's.
        let requested = [hunt.candidateIDs[1], hunt.candidateIDs[0]]

        let first = try await runPropose(dispatcher, analysisRef: hunt.ref, candidateIDs: requested)
        try expectProposeEnvelopeConforms(first, path: "first")
        let firstRows = proposalRows(first)
        #expect(firstRows.allSatisfy { $0["candidate_id"] == nil }, "candidate IDs must not be echoed")
        #expect(rowStatuses(firstRows) == ["created", "created"], "a first proposal is created")
        let tunnelIDs = rowTunnelIDs(firstRows)
        try #require(tunnelIDs.count == 2, "each created row carries its tunnel_id; got \(tunnelIDs.count)")
        #expect(Set(tunnelIDs).count == 2, "distinct pairs file distinct tunnels")
        let tunnels = try await kit.allTunnels(in: handle)
        for (index, tunnelID) in tunnelIDs.enumerated() {
            let tunnel = try #require(tunnels.first { $0.id.lowercased() == tunnelID })
            let endpoints = Set([tunnel.sourceDrawerId, tunnel.targetDrawerId].compactMap { $0?.lowercased() })
            #expect(endpoints == hunt.pairs[1 - index], "rows follow the reversed candidate order")
        }
        for (index, row) in firstRows.enumerated() {
            expectRowShape(row, path: "first.candidates[\(index)]")
        }

        let repeated = try await runPropose(dispatcher, analysisRef: hunt.ref, candidateIDs: requested)
        try expectProposeEnvelopeConforms(repeated, path: "repeat")
        let repeatRows = proposalRows(repeated)
        #expect(repeatRows.allSatisfy { $0["candidate_id"] == nil }, "candidate IDs must not be echoed")
        #expect(rowStatuses(repeatRows) == ["existing", "existing"], "a live proposal answers existing")
        #expect(rowTunnelIDs(repeatRows) == tunnelIDs, "an existing proposal keeps its tunnel_id")
        #expect(repeatRows.map { $0["lifecycle"] } == firstRows.map { $0["lifecycle"] },
                "an existing proposal keeps its lifecycle")
        for (index, row) in repeatRows.enumerated() {
            expectRowShape(row, path: "repeat.candidates[\(index)]")
        }
    }

    /// The hunt's expiry: the base instant plus `AriaV2Contradictions.analysisLifetime`
    /// (600 s), floored to whole UTC seconds.
    private static let huntExpiryWholeSeconds = "2023-11-14T22:23:20Z"

    private func rowStatuses(_ rows: [[String: JSONValue]]) -> [String] {
        rows.compactMap { $0["status"]?.stringValue }
    }

    private func rowTunnelIDs(_ rows: [[String: JSONValue]]) -> [String] {
        rows.compactMap { $0["tunnel_id"]?.stringValue }
    }
}
