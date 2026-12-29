// UtilityTierTests+ProposeStaleAndSettled.swift: moot_propose_contradictions through
// tools/call refuses a stale selection whole and settles a withdrawn pair.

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

extension UtilityTierTests {

    @Test func proposeStaleAfterEndpointEditThroughToolsCall() async throws {
        let (kit, handle) = try await makeProposeEstate(owner: "propose-stale")
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = makeProposeDispatcher(kit, handle)
        let hunt = try await dispatcher.dispatch(name: "moot_hunt_contradictions", arguments: .object([:]))
        let body = try #require(data(of: hunt))
        let reference = try #require(body["analysis_ref"]?.stringValue)
        let rows = try #require(body["candidates"]?.arrayValue)
        try #require(rows.count >= 2)
        let first = try #require(rows[0].objectValue)
        let second = try #require(rows[1].objectValue)
        let firstID = try #require(first["candidate_id"]?.stringValue)
        let secondID = try #require(second["candidate_id"]?.stringValue)
        let firstPair = Set(try ["source", "target"].map {
            try #require(first[$0]?.objectValue?["memory_id"]?.stringValue)
        })
        let secondPair = Set(try ["source", "target"].map {
            try #require(second[$0]?.objectValue?["memory_id"]?.stringValue)
        })
        let changedID = try #require(secondPair.subtracting(firstPair).first)
        let updated = try await kit.setSubjectRepresentation(
            in: handle, drawerId: changedID, subject: "Edited subject",
            pipelineVersion: "test", at: Self.fixtureCaptureInstant)
        #expect(updated == 1)

        let result = try await runPropose(dispatcher, analysisRef: reference, candidateIDs: [firstID, secondID])
        let error = try #require(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue)
        #expect(result.objectValue?["isError"] == .bool(true))
        #expect(error["code"] == .string("proposal_stale"))
        #expect(error["message"] == .string("A selected candidate changed; run a fresh contradiction hunt."))
        #expect(error["retryable"] == .bool(true))

        let tunnels = try await kit.allTunnels(in: handle)
        let pairs = tunnels.map { Set([$0.sourceDrawerId, $0.targetDrawerId].compactMap { $0?.lowercased() }) }
        // The selection files all or nothing.
        #expect(!pairs.contains(firstPair), "the first candidate must not be filed when a later candidate is stale")
        #expect(!pairs.contains(secondPair), "the stale second candidate must not be filed")
    }

    /// A stale first selection refuses the request before either its pair or the
    /// still-valid later pair is filed.
    @Test func proposeFirstStaleHaltsBeforeLaterCandidatesThroughToolsCall() async throws {
        let (kit, handle) = try await makeProposeEstate(owner: "propose-first-stale")
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = makeProposeDispatcher(kit, handle)
        let hunt = try await dispatcher.dispatch(name: "moot_hunt_contradictions", arguments: .object([:]))
        let body = try #require(data(of: hunt))
        let reference = try #require(body["analysis_ref"]?.stringValue)
        let rows = try #require(body["candidates"]?.arrayValue)
        try #require(rows.count >= 2)
        let first = try #require(rows[0].objectValue)
        let second = try #require(rows[1].objectValue)
        let firstID = try #require(first["candidate_id"]?.stringValue)
        let secondID = try #require(second["candidate_id"]?.stringValue)
        let firstPair = Set(try ["source", "target"].map {
            try #require(first[$0]?.objectValue?["memory_id"]?.stringValue)
        })
        let secondPair = Set(try ["source", "target"].map {
            try #require(second[$0]?.objectValue?["memory_id"]?.stringValue)
        })
        let changedID = try #require(firstPair.subtracting(secondPair).first)
        let updated = try await kit.setSubjectRepresentation(
            in: handle, drawerId: changedID, subject: "Edited subject",
            pipelineVersion: "test", at: Self.fixtureCaptureInstant)
        #expect(updated == 1)

        let result = try await runPropose(dispatcher, analysisRef: reference, candidateIDs: [firstID, secondID])
        let error = try #require(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue)
        #expect(result.objectValue?["isError"] == .bool(true))
        #expect(error["code"] == .string("proposal_stale"))
        #expect(error["message"] == .string("A selected candidate changed; run a fresh contradiction hunt."))
        #expect(error["retryable"] == .bool(true))

        let tunnels = try await kit.allTunnels(in: handle)
        let pairs = tunnels.map { Set([$0.sourceDrawerId, $0.targetDrawerId].compactMap { $0?.lowercased() }) }
        #expect(!pairs.contains(firstPair), "the stale first candidate must not be filed")
        #expect(!pairs.contains(secondPair), "filing must halt before the later candidate")
    }

    /// A user reject withdraws a filed proposal permanently. Proposing the same selection
    /// again answers `settled` for the withdrawn pair, with only `status`.
    /// The still-live pair in the same request answers `existing` with its
    /// own tunnel_id.
    @Test func proposeSettledAfterWithdrawalThroughToolsCall() async throws {
        let (kit, handle) = try await makeProposeEstate(owner: "propose-settled")
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = makeProposeDispatcher(kit, handle)
        let hunt = try await runProposeHunt(dispatcher)
        let requested = [hunt.candidateIDs[1], hunt.candidateIDs[0]]

        let first = try await runPropose(dispatcher, analysisRef: hunt.ref, candidateIDs: requested)
        let firstRows = proposalRows(first)
        try #require(firstRows.count == 2,
                     "the first propose must return one row per candidate; got \(firstRows.count)")
        let withdrawnTunnel = try #require(
            firstRows[0]["tunnel_id"]?.stringValue, "the created row must carry tunnel_id")
        let keptTunnel = try #require(
            firstRows[1]["tunnel_id"]?.stringValue, "the created row must carry tunnel_id")

        // The user rejects the first proposal: a permanent withdrawal. The public
        // lane never acts as the user, so the verdict runs under the trusted user.
        let userContext = AriaV2MemoryOperationContext(
            estateID: handle.estateUUID, callerID: AriaV2ReviewTunnelRequest.userReviewer,
            serverIdentity: "utility-tier-tests").actingAsTrustedUser(AriaV2TrustedUser())
        let reject = try await AriaV2MemoryMutations(kit: kit, handle: handle, context: userContext)
            .review(arguments: .object(["tunnel_id": .string(withdrawnTunnel), "decision": .string("reject")]))
        #expect(reject.objectValue?["isError"] == .bool(false), "reject must succeed; got \(reject)")
        #expect(data(of: reject)?.isEmpty == true, "the user verdict must not be echoed")

        let retry = try await runPropose(dispatcher, analysisRef: hunt.ref, candidateIDs: requested)
        try expectProposeEnvelopeConforms(retry, path: "retry")
        let rows = proposalRows(retry)
        try #require(rows.count == 2,
                     "the retry must return one row per candidate; got \(rows.count)")
        expectRowShape(rows[0], path: "retry.candidates[0]")
        #expect(rows[0]["candidate_id"] == nil, "the withdrawn pair's supplied ID must not be echoed")
        #expect(rows[0]["status"] == .string("settled"), "a withdrawn pair settles")
        expectRowShape(rows[1], path: "retry.candidates[1]")
        #expect(rows[1]["candidate_id"] == nil, "the live pair's supplied ID must not be echoed")
        #expect(rows[1]["status"] == .string("existing"), "a live pair answers existing")
        #expect(rows[1]["tunnel_id"] == .string(keptTunnel), "the live pair keeps its tunnel_id")
    }
}
