// ContradictionHuntTests+Proposals.swift
// ContradictionHuntTests: tunnel proposal, caller instant, quiesced refusal, dedup and borderline cases (suite declared in ContradictionHuntTests.swift).

import Testing
import Foundation
import LocusKit
@testable import SynapseKit
import CorpusKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension ContradictionHuntTests {

    @Test("strong cue proposes a contradicts tunnel with proposed/derived state")
    func strongCueProposesTunnel() async throws {
        let (kit, handle, vectorStore) = try await makeKit()
        let a = try await plant(
            "the api timeout is 30 seconds",
            engram: near, kit: kit, handle: handle, vectorStore: vectorStore)
        let b = try await plant(
            "the api timeout is 90 seconds",
            engram: near, kit: kit, handle: handle, vectorStore: vectorStore)
        try await plant(
            "grocery list apples and oranges",
            engram: far, kit: kit, handle: handle, vectorStore: vectorStore)

        let report = try await kit.huntContradictions(in: handle, now: Self.t0)

        #expect(report.vectorStoreAvailable)
        #expect(report.proposed.count == 1)
        let proposal = try #require(report.proposed.first)
        #expect(proposal.cueKind == "value_divergence")
        #expect(Set([proposal.sourceDrawerID, proposal.targetDrawerID]) == Set([a.id, b.id]))

        // The tunnel persisted with the hunter's review state.
        let estate = try await kit.estate(for: handle)
        let tunnel = try #require(
            try await estate.allTunnels().first { $0.id == proposal.tunnelID })
        #expect(tunnel.kind == .contradicts)
        #expect(tunnel.lifecycle == .proposed)
        #expect(tunnel.originClass == .derived)
        #expect(tunnel.addedBy == "contradiction-hunter")
    }

    /// The hunter files its proposed tunnel at the hunt's `now`, an instant
    /// distinct from the drawers' and vectors' filing clock.
    @Test("hunter tunnel is filed at the hunt's caller instant")
    func hunterTunnelStampsCallerInstant() async throws {
        let (kit, handle, vectorStore) = try await makeKit()
        let huntInstant = Self.t0 + 3_600
        try await plant(
            "the api timeout is 30 seconds",
            engram: near, kit: kit, handle: handle, vectorStore: vectorStore)
        try await plant(
            "the api timeout is 90 seconds",
            engram: near, kit: kit, handle: handle, vectorStore: vectorStore)

        let report = try await kit.huntContradictions(in: handle, now: huntInstant)
        let proposal = try #require(report.proposed.first)
        let estate = try await kit.estate(for: handle)
        let tunnel = try #require(try await estate.getTunnel(id: proposal.tunnelID))
        #expect(tunnel.filedAt == huntInstant)
    }

    @Test("quiesced hunt refuses a strong-candidate tunnel before filing")
    func quiescedStrongCandidateDoesNotFileTunnel() async throws {
        let (kit, handle, vectorStore) = try await makeKit()
        try await plant(
            "the api timeout is 30 seconds",
            engram: near, kit: kit, handle: handle, vectorStore: vectorStore)
        try await plant(
            "the api timeout is 90 seconds",
            engram: near, kit: kit, handle: handle, vectorStore: vectorStore)
        let estate = try await kit.estate(for: handle)
        try await kit.quiesce(handle)

        await #expect(throws: GeniusLocusKitError.self) {
            _ = try await kit.huntContradictions(in: handle, now: Self.t0)
        }
        #expect(try await estate.allTunnels().isEmpty,
                "quiesced strong-candidate filing must not reach tunnel storage")
    }

    @Test("second pass deduplicates; rejection is durable")
    func dedupIsDurable() async throws {
        let (kit, handle, vectorStore) = try await makeKit()
        try await plant(
            "the api timeout is 30 seconds",
            engram: near, kit: kit, handle: handle, vectorStore: vectorStore)
        try await plant(
            "the api timeout is 90 seconds",
            engram: near, kit: kit, handle: handle, vectorStore: vectorStore)

        let first = try await kit.huntContradictions(in: handle, now: Self.t0)
        #expect(first.proposed.count == 1)

        // Re-run: the pair is settled by the existing proposed tunnel.
        let second = try await kit.huntContradictions(in: handle, now: Self.t0)
        #expect(second.proposed.isEmpty)
        #expect(second.deduplicated == 1)

        // Reject the proposal — the withdrawn tunnel still settles the pair.
        let estate = try await kit.estate(for: handle)
        try await estate.respondToTunnel(
            id: first.proposed[0].tunnelID, accept: false,
            changedBy: "hunt-tests", now: Self.t0)
        let third = try await kit.huntContradictions(in: handle, now: Self.t0)
        #expect(third.proposed.isEmpty)
        #expect(third.deduplicated == 1)
    }

    @Test("borderline cue is returned for adjudication, never persisted")
    func borderlineIsReturnedNotPersisted() async throws {
        let (kit, handle, vectorStore) = try await makeKit()
        // Negation asymmetry over a short claim: similarity lands in the
        // borderline band (see ConflictCueTests pinned vectors).
        try await plant(
            "Bob lives in Paris",
            engram: near, kit: kit, handle: handle, vectorStore: vectorStore)
        try await plant(
            "Bob does not live in Paris",
            engram: near, kit: kit, handle: handle, vectorStore: vectorStore)

        let report = try await kit.huntContradictions(in: handle, now: Self.t0)

        #expect(report.proposed.isEmpty)
        #expect(report.borderline.count == 1)
        let candidate = try #require(report.borderline.first)
        #expect(candidate.cueKind == "negation_asymmetry")
        #expect(!candidate.sourceSnippet.isEmpty)

        // Nothing persisted for borderline findings.
        let estate = try await kit.estate(for: handle)
        let contradicts = try await estate.allTunnels().filter { $0.kind == .contradicts }
        #expect(contradicts.isEmpty)
    }
}
