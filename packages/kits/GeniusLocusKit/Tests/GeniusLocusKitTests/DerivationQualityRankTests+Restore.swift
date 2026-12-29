// DerivationQualityRankTests+Restore.swift
//
// DerivationQualityRankTests: the receiver restoring its best surviving result and
// recording the deciding gate (suite declared in DerivationQualityRankTests.swift).

import FactExtractionKit
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@_spi(Testing) @testable import GeniusLocusKit
import SubstrateTypes

extension DerivationQualityRankTests {

    @Test("the receiver restores its best surviving result after the accepted one is deleted")
    func receiverRestoresTheBestSurvivor() async throws {
        let f = try await fixture("rank-restore")
        let weak = try await staged(f, "weak", at: 1)
        let best = try await staged(f, "best", at: 2)
        let strong = try await staged(f, "strong", at: 3)
        _ = try await f.kit.reconcileDerivedArtifacts(f.handle, now: now, policies: f.policies)
        let store = DerivationStore(storage: f.storage)
        #expect(try await store.accepted(workKey: f.work)?.resultID == best.resultID)
        try await deleteBySync(f, best)
        #expect(try await store.accepted(workKey: f.work) == nil, "the pointer names a missing result")
        let report = try await f.kit.reconcileDerivedArtifacts(f.handle, now: now.addingTimeInterval(1), policies: f.policies)
        #expect(report.restored == 1)
        #expect(try await store.accepted(workKey: f.work)?.resultID == strong.resultID,
            "the strong survivor, not the weak one and not whichever arrives next")
        #expect(try await storedRank(f, weak) == 2)
        try await f.kit.close(f.handle)
    }

    @Test("a result arriving after the accepted one is deleted is ranked against the restored survivor")
    func arrivalIsRankedAgainstTheRestoredSurvivor() async throws {
        let f = try await fixture("rank-arrival")
        let best = try await staged(f, "best", at: 1)
        let strong = try await staged(f, "strong", at: 2)
        _ = try await f.kit.reconcileDerivedArtifacts(f.handle, now: now, policies: f.policies)
        try await deleteBySync(f, best)
        let late = try await staged(f, "weak", at: 3)
        #expect(try await f.kit.acceptTransferredDerivation(f.handle, resultID: late.resultID, policies: f.policies, now: now) == .retained,
            "the weak arrival loses to the restored strong survivor")
        #expect(try await DerivationStore(storage: f.storage).accepted(workKey: f.work)?.resultID == strong.resultID)
        try await f.kit.close(f.handle)
    }

    @Test("a survivor that no longer validates is passed over for the next one")
    func survivorThatNoLongerValidatesIsSkipped() async throws {
        let f = try await fixture("rank-skip")
        let best = try await staged(f, "best", at: 1)
        _ = try await staged(f, "strong", at: 2)
        let weak = try await staged(f, "weak", at: 3)
        _ = try await f.kit.reconcileDerivedArtifacts(f.handle, now: now, policies: f.policies)
        try await deleteBySync(f, best)
        // The receiver's policy no longer qualifies the strong profile.
        let narrowed = DerivationReceiverPolicies(accepted: [DerivationAcceptancePolicy(taskID: f.work.taskID,
            semanticRecipeID: f.work.semanticRecipeID, catalogID: f.work.catalogID,
            targetPolicyRevision: f.work.targetPolicyRevision, qualityRanks: ["weak": 2])])
        let report = try await f.kit.reconcileDerivedArtifacts(f.handle, now: now.addingTimeInterval(1), policies: narrowed)
        #expect(report.restored == 1)
        #expect(try await DerivationStore(storage: f.storage).accepted(workKey: f.work)?.resultID == weak.resultID,
            "a stored rank orders the candidates; the acceptance itself decides")
        try await f.kit.close(f.handle)
    }

    @Test("a survivor whose acceptance throws is passed over: the pass succeeds and the next survivor is restored")
    func survivorWhoseAcceptanceThrowsIsSkipped() async throws {
        let f = try await fixture("rank-throws")
        let best = try await staged(f, "best", at: 1)
        let strong = try await staged(f, "strong", at: 2)
        let weak = try await staged(f, "weak", at: 3)
        _ = try await f.kit.reconcileDerivedArtifacts(f.handle, now: now, policies: f.policies)
        try await deleteBySync(f, best)
        let broken = strong.resultID
        await f.kit.setReceiverAcceptanceFault { id in if id == broken { throw SurvivorFault() } }
        let report = try await f.kit.reconcileDerivedArtifacts(f.handle, now: now.addingTimeInterval(1), policies: f.policies)
        #expect(report.restored == 1)
        #expect(try await DerivationStore(storage: f.storage).accepted(workKey: f.work)?.resultID == weak.resultID)
        try await f.kit.close(f.handle)
    }

    @Test("the receiver records the gate that decided each acceptance: policy, then commit, then the accepted pointer")
    func receiverRecordsTheDecidingGate() async throws {
        let f = try await fixture("rank-decision")
        let unranked = try await staged(f, "unranked", at: 1)
        let best = try await staged(f, "best", at: 2)
        let rows: [(result: DerivationResult, expected: ReceiverAcceptanceDecision)] = [
            (unranked, .init(.policy, .refused)),
            (best, .init(.commit, .accepted)),
            (best, .init(.alreadyAccepted, .retained)),
        ]
        for row in rows {
            let disposition = try await f.kit.acceptTransferredDerivation(f.handle, resultID: row.result.resultID,
                policies: f.policies, now: now)
            #expect(disposition == row.expected.disposition, "\(row.expected.stage)")
            #expect(await f.kit.receiverAcceptanceDecision(for: f.handle) == row.expected)
        }
        try await f.kit.close(f.handle)
        #expect(await f.kit.receiverAcceptanceDecision(for: f.handle) == nil, "close drops the estate's decision")
    }

    @Test("a survivor this device never ranked (a result retained before format 1.16) is still restored")
    func unrankedSurvivorIsRestored() async throws {
        let f = try await fixture("rank-unranked")
        let best = try await staged(f, "best", at: 1)
        let strong = try await staged(f, "strong", at: 2)
        _ = try await f.kit.reconcileDerivedArtifacts(f.handle, now: now, policies: f.policies)
        _ = try await f.storage.rowStore.update(table: "derivation_results", values: ["quality_rank": .null],
            where: .eq(Column(table: "derivation_results", name: "id"), .text(strong.resultID)))
        #expect(try await storedRank(f, strong) == nil)
        try await deleteBySync(f, best)
        let report = try await f.kit.reconcileDerivedArtifacts(f.handle, now: now.addingTimeInterval(1), policies: f.policies)
        #expect(report.restored == 1)
        #expect(try await DerivationStore(storage: f.storage).accepted(workKey: f.work)?.resultID == strong.resultID)
        try await f.kit.close(f.handle)
    }
}

/// The failure the receiver acceptance test seam injects.
private struct SurvivorFault: Error {}
