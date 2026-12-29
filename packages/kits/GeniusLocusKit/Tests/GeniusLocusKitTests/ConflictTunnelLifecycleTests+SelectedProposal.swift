// ConflictTunnelLifecycleTests+SelectedProposal.swift
// ConflictTunnelLifecycleTests: selected proposals filed through fresh digests (suite declared in ConflictTunnelLifecycleTests.swift).

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateML
@testable import GeniusLocusKit

extension ConflictTunnelLifecycleTests {

    // MARK: - Selected proposal (atomic fresh-digest filing)

    /// The replay identity every selected-proposal test files under.
    static let replayIdentity = "aria-v2:test-1"

    /// Two captured drawers and a hand-built tier-1 finding over them. The
    /// filer verifies digests and endpoints, not the proof, so the finding
    /// need not come from a sweep.
    private func selectablePair(
        owner: String
    ) async throws -> (GeniusLocusKit, EstateHandle, LocusKit.Estate, TierFinding) {
        let (kit, handle, estate) = try await openEstate(owner: owner)
        var ids: [String] = []
        for content in ["Launch is 2026-09-15.", "Launch is 2026-10-01."] {
            ids.append(try await kit.capture(handle, CaptureFrame(
                content: content,
                channel: .typed,
                room: "tunnel-lifecycle-tests",
                latticeAnchor: LatticeAnchor(udcCode: "000"),
                addedBy: "tunnel-lifecycle-tests",
                embeddingModelID: "test-model-v1"), now: Self.now).id)
        }
        let ordered = TieredContradictionCore.orderedPair(ids[0], ids[1])
        let finding = TierFinding(
            tier: .typedProven,
            pairKey: TieredContradictionCore.pairKey(ids[0], ids[1]),
            drawerA: ordered.a, drawerB: ordered.b,
            cueKind: nil, ruleID: "dim.decision.launch_date", ruleVersion: 1, score: nil,
            sourceSnippet: nil, targetSnippet: nil,
            resultID: "result-1", coordinateDigest: "digest-1",
            sensitivityCeilingRaw: AdjectiveSensitivity.normal.rawValue)
        return (kit, handle, estate, finding)
    }

    /// Selection binds digests over the freshly read stored drawers and names
    /// the proposal by its renewal identity; filing creates one proposed
    /// tunnel at the caller's `now`.
    @Test func selectedProposalFilesThroughFreshDigests() async throws {
        let (kit, handle, estate, finding) = try await selectablePair(owner: "selected-fresh")
        let proposal = try #require(try await kit.selectedConflictProposal(
            for: finding, replayIdentity: Self.replayIdentity, in: handle))
        #expect(proposal.tier == 1)
        #expect(proposal.renewalIdentity == "dcp: dim.decision.launch_date@1")
        #expect(proposal.label == proposal.renewalIdentity)
        #expect(proposal.replayIdentity == Self.replayIdentity)

        let stored = try await estate.getDrawers(ids: [proposal.sourceDrawerID, proposal.targetDrawerID])
        let source = try #require(stored.first { $0.id == proposal.sourceDrawerID })
        let target = try #require(stored.first { $0.id == proposal.targetDrawerID })
        let expected = try AtomicConflictProposalRequest.digests(
            source: source, target: target, tier: 1, renewalIdentity: proposal.renewalIdentity)
        #expect(proposal.sourceDigest == expected.sourceDigest)
        #expect(proposal.evidenceDigest == expected.evidenceDigest)

        let outcome = try await kit.fileSelectedConflictProposalBatch([proposal], in: handle, now: Self.fileInstant)
        guard case .filed(let outcomes) = outcome, outcomes.count == 1,
              case .created(let created) = outcomes[0] else {
            Issue.record("expected .filed([.created]), got \(outcome)")
            return
        }
        let tunnel = try #require(try await estate.getTunnel(id: created.id))
        #expect(tunnel.filedAt == Self.fileInstant)
        #expect(tunnel.label.hasPrefix(proposal.renewalIdentity))
        #expect(tunnel.lifecycle == .proposed)
    }

    /// Filing the same selected proposal twice replays the first tunnel.
    @Test func selectedProposalExactReplayReturnsExisting() async throws {
        let (kit, handle, _, finding) = try await selectablePair(owner: "selected-replay")
        let proposal = try #require(try await kit.selectedConflictProposal(
            for: finding, replayIdentity: Self.replayIdentity, in: handle))
        let first = try await kit.fileSelectedConflictProposalBatch([proposal], in: handle, now: Self.fileInstant)
        guard case .filed(let firstOutcomes) = first, firstOutcomes.count == 1,
              case .created(let created) = firstOutcomes[0] else {
            Issue.record("expected .filed([.created]), got \(first)")
            return
        }
        let second = try await kit.fileSelectedConflictProposalBatch([proposal], in: handle, now: Self.fileInstant + 60)
        guard case .filed(let secondOutcomes) = second, secondOutcomes.count == 1,
              case .existing(let existing) = secondOutcomes[0] else {
            Issue.record("expected .filed([.existing]), got \(second)")
            return
        }
        #expect(existing.id == created.id)
    }

    /// A target withdrawn after selection is no longer a live endpoint.
    @Test func selectedProposalTombstonedTargetIsStale() async throws {
        let (kit, handle, estate, finding) = try await selectablePair(owner: "selected-withdrawn")
        let proposal = try #require(try await kit.selectedConflictProposal(
            for: finding, replayIdentity: Self.replayIdentity, in: handle))
        try await kit.withdraw(handle, WithdrawFrame(rowID: proposal.targetDrawerID), now: Self.now)

        let outcome = try await kit.fileSelectedConflictProposalBatch([proposal], in: handle, now: Self.fileInstant)
        #expect(outcome == .stale(index: 0, sourceDrawerID: proposal.sourceDrawerID,
                                  targetDrawerID: proposal.targetDrawerID))
        #expect(try await estate.allTunnels().filter { $0.kind == .contradicts }.isEmpty)
    }

    /// The decline policy ignores a withdrawn tunnel outside the matrix label
    /// families (no tier) and settles on a same-tier same-renewal rejection.
    @Test func selectedProposalDeclineHistoryIgnoresUnknownTier() async throws {
        func plantWithdrawn(
            _ label: String, on proposal: SelectedConflictProposal,
            _ kit: GeniusLocusKit, _ handle: EstateHandle, _ estate: LocusKit.Estate
        ) async throws {
            let drawers = try await estate.getDrawers(ids: [proposal.sourceDrawerID, proposal.targetDrawerID])
            let source = try #require(drawers.first { $0.id == proposal.sourceDrawerID })
            let target = try #require(drawers.first { $0.id == proposal.targetDrawerID })
            let names = try await estate.resolveNodeNames(
                parentNodeIds: [source.parentNodeId, target.parentNodeId])
            let sourceNames = try #require(names[source.parentNodeId])
            let targetNames = try #require(names[target.parentNodeId])
            _ = try await kit.captureTunnel(handle, TunnelCaptureFrame(
                sourceWing: sourceNames.wing, sourceRoom: sourceNames.room,
                targetWing: targetNames.wing, targetRoom: targetNames.room,
                label: label, addedBy: "tunnel-lifecycle-tests",
                sourceDrawerId: source.id, targetDrawerId: target.id,
                kind: .contradicts, originClass: .derived, lifecycle: .withdrawn), now: Self.now)
        }

        let (kit, handle, estate, finding) = try await selectablePair(owner: "selected-foreign-decline")
        let proposal = try #require(try await kit.selectedConflictProposal(
            for: finding, replayIdentity: Self.replayIdentity, in: handle))
        try await plantWithdrawn("hunter: x", on: proposal, kit, handle, estate)
        let foreign = try await kit.fileSelectedConflictProposalBatch([proposal], in: handle, now: Self.fileInstant)
        guard case .filed(let outcomes) = foreign, outcomes.count == 1,
              case .created = outcomes[0] else {
            Issue.record("a foreign-label rejection must not suppress; got \(foreign)")
            return
        }

        let (kit2, handle2, estate2, finding2) = try await selectablePair(owner: "selected-same-decline")
        let proposal2 = try #require(try await kit2.selectedConflictProposal(
            for: finding2, replayIdentity: Self.replayIdentity, in: handle2))
        try await plantWithdrawn(
            "\(proposal2.renewalIdentity) result=old", on: proposal2, kit2, handle2, estate2)
        let same = try await kit2.fileSelectedConflictProposalBatch([proposal2], in: handle2, now: Self.fileInstant)
        #expect(same == .filed([.settled]))
    }
}
