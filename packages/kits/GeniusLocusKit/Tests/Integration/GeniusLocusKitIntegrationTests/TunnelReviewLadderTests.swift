// TunnelReviewLadderTests.swift
//
// Review ladder on a real estate: tier-labeled filing, the endorsement
// ledger, contested detection and human-authoritative activation. Swift
// leg; the Rust coordinator tests mirror these cases. The pure
// decline-matrix and queue-ranking cases are unit tests in
// ConflictTunnelLifecycleTests.swift and ReviewQueueRankingTests.swift.

import Testing
import Foundation
import LocusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateML
import SubstrateTypes
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

// Tier-labeled filing is here; the endorsement ledger is in TunnelReviewLadderTests+Endorsement.swift
// and human-authoritative activation with the OCC guard in TunnelReviewLadderTests+Activation.swift.
// The review instant and the typed-proof helper are in TunnelReviewLadderTestsSupport.swift.

@Suite("Tunnel review ladder — MXE-CT3 P2.5", .serialized)
struct TunnelReviewLadderTests {

    // MARK: - Tier-labeled filing

    @Test("lexical findings file as tier-labeled .proposed tunnels")
    func tier3FilingHappyPath() async throws {
        let (kit, handle, estate, vectorStore) = try await makeKit(owner: "ladder-file")
        _ = try await plant("the api timeout is 30 seconds",
                            kit: kit, handle: handle, vectorStore: vectorStore)
        _ = try await plant("the api timeout is 90 seconds",
                            kit: kit, handle: handle, vectorStore: vectorStore)

        let report = try await kit.proposeConflictTunnels(in: handle, now: Self.t0)
        #expect(report.proposedTunnelIDs.isEmpty) // no typed proof planted
        #expect(report.proposedTier2IDs.isEmpty)
        #expect(report.proposedTier3IDs.count == 1)

        let tunnels = try await estate.allTunnels().filter { $0.kind == .contradicts }
        #expect(tunnels.count == 1)
        let filed = try #require(tunnels.first)
        #expect(filed.lifecycle == .proposed)
        #expect(filed.label.hasPrefix("tier3:value_divergence@\(GeniusLocusKit.conflictCueVersion) "))
        #expect(!filed.isEndorsed && !filed.isContested)

        // Second pass: the live proposal suppresses re-filing.
        let second = try await kit.proposeConflictTunnels(in: handle, now: Self.t0)
        #expect(second.proposedTier3IDs.isEmpty)
        #expect(second.suppressed >= 1)
    }

    @Test("user-rejected tier-1 label suppresses lower-tier refiling of the same pair")
    func userRejectT1SuppressesLowerTiers() async throws {
        let (kit, handle, estate, vectorStore) = try await makeKit(owner: "ladder-t1-reject")
        let a = try await plant("the api timeout is 30 seconds",
                                kit: kit, handle: handle, vectorStore: vectorStore)
        let b = try await plant("the api timeout is 90 seconds",
                                kit: kit, handle: handle, vectorStore: vectorStore)
        try await proveTyped("Sarah Chen L1", a, b, kit: kit, handle: handle)

        // Tier-1 files first (and the live claim suppresses the
        // tier-3 filing of the same pair within the same pass).
        let first = try await kit.proposeConflictTunnels(in: handle, now: Self.t0)
        #expect(first.proposedTunnelIDs.count == 1)
        #expect(first.proposedTier3IDs.isEmpty)

        // The user rejects the PROOF.
        try await estate.respondToTunnel(
            id: try #require(first.proposedTunnelIDs.first),
            accept: false, changedBy: "bob", now: Self.t0)

        // Re-propose: tier-1 stays rejected (F14) AND the tier-3 maybe
        // is suppressed too — the user did not want this pair.
        let second = try await kit.proposeConflictTunnels(in: handle, now: Self.t0)
        #expect(second.proposedTunnelIDs.isEmpty)
        #expect(second.proposedTier2IDs.isEmpty)
        #expect(second.proposedTier3IDs.isEmpty)
        #expect(second.suppressed >= 2)
    }

    @Test("AI-rejected tier-3 never suppresses a typed tier-1 proposal")
    func aiRejectT3ThenTypedT1Proposes() async throws {
        let (kit, handle, estate, vectorStore) = try await makeKit(owner: "ladder-t3-reject")
        let a = try await plant("the api timeout is 30 seconds",
                                kit: kit, handle: handle, vectorStore: vectorStore)
        let b = try await plant("the api timeout is 90 seconds",
                                kit: kit, handle: handle, vectorStore: vectorStore)

        // Tier-3 files, then a model reviewer rejects it (withdraw).
        let first = try await kit.proposeConflictTunnels(in: handle, now: Self.t0)
        let tier3ID = try #require(first.proposedTier3IDs.first)
        let objection = try await kit.objectToTunnel(
            in: handle, tunnelID: tier3ID, reviewerID: "claude",
            tierLens: .lexicalValue, now: Self.t0)
        #expect(objection.withdrawn)
        #expect(!objection.contested)
        // The withdrawal carries the model's identity — reopenable.
        let withdrawn = try #require(try await estate.getTunnel(id: tier3ID))
        #expect(withdrawn.lifecycle == .withdrawn)
        let ledger = try TunnelReviewLedger.parse(withdrawn.ext)
        #expect(ledger.objections.map(\.by) == ["claude"])
        #expect(ledger.reviewedBy == "claude")

        // Typed proof arrives: tier 1 proposes DESPITE the tier-3
        // rejection (lower never suppresses higher) — and the tier-3
        // refiling stays suppressed (same renewal key).
        try await proveTyped("Sarah Chen L2", a, b, kit: kit, handle: handle)
        let second = try await kit.proposeConflictTunnels(in: handle, now: Self.t0)
        #expect(second.proposedTunnelIDs.count == 1)
        #expect(second.proposedTier3IDs.isEmpty)
    }
}
