// MigrationBenchmarkTests+ByIDConfirm.swift
//
// The stateless by-id confirm path, as the MCP confirm tool calls it with ids
// from an earlier report.

import Testing
import Foundation
import CorpusKit
import GeniusLocusKit
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit
import Synchronization
@testable import CognitionKit
import CognitionKitTestSupport

extension MigrationBenchmarkTests {

    // MARK: - Stateless (by-id) confirm path — the ARIA_MCP boundary

    // slow: end-to-end product validation (live estate, FDC build)
    @Test("id-based confirm promotes winner and discards losers")
    func idBasedConfirmPromotesWinnerAndDiscardsLosers() async throws {
        // Acquire the lock: MigrationBenchmark.run emits. See the file comment in
        // MigrationBenchmarkTests.swift.
        try await withSharedCognitionLock {
            let (kit, handle) = try await makeEstate()
            let origin = ExternalCorpus(name: "src", entries: [
                ExternalEntry(id: "a", content: "alpha topic concerning felines", tags: []),
                ExternalEntry(id: "b", content: "beta topic concerning canines", tags: []),
            ])
            let input = MigrationBenchmark.Input(
                origin: origin,
                plans: [
                    plan("flat", room: "r1", code: "000"),
                    plan("nested", room: "r2", code: "100"),
                ], now: benchmarkNow)
            let recipe = MigrationBenchmark()
            let out = try await recipe.run(input: input, estate: handle, kit: kit)

            let winnerID = try #require(out.comparisonReport.winnerBranchID)
            let loserIDs = out.comparisonReport.rankings
                .map(\.branchID)
                .filter { $0 != winnerID }

            // Confirm by id only — exactly what the stateless MCP confirm
            // tool has after a separate run call: ids from the prior report.
            let outcomes = try await recipe.confirmPromotion(
                winnerBranchID: winnerID,
                discardBranchIDs: loserIDs,
                estate: handle,
                kit: kit, now: confirmationNow)

            // Every loser reports `discarded`, one outcome per distinct id, in
            // uuidString order.
            let expectedOutcomes = loserIDs
                .map { MigrationDiscardOutcome(branchID: $0, status: .discarded) }
                .sorted { $0.branchID.uuidString < $1.branchID.uuidString }
            #expect(outcomes == expectedOutcomes)

            // Resolve the winner back through the GLK accessor and assert it
            // was promoted; every loser was discarded.
            let winner = try #require(await kit.branchHandle(for: winnerID))
            #expect(winner.status == .won)
            for id in loserIDs {
                let loser = try #require(await kit.branchHandle(for: id))
                #expect(loser.status == .discarded)
            }
        }
    }

    @Test("id-based confirm refuses a discarded branch with no caller claim")
    func idBasedConfirmRefusesDiscardedBranch() async throws {
        let (ledger, kit, handle) = await makeSeam()
        // Derive one ledger branch and discard it directly, as a confirmed discard
        // does to a disqualified branch (`run` only marks it). Naming it as
        // winner, with no disqualification claim supplied by the caller, must
        // raise silentConceptLoss BEFORE any promotion (C-5 across the boundary).
        let branch = ledger.derive("p")
        try await branch.discard(now: branchSetupNow)
        await #expect {
            try await ledger.recipe.confirmPromotion(
                winnerBranchID: branch.branchID,
                discardBranchIDs: [],
                estate: handle, reads: ledger.reads, kit: kit, now: confirmationNow)
        } throws: { error in
            guard case RecipeError.silentConceptLoss = error else { return false }
            return true
        }
        // The branch was never promoted — still discarded.
        #expect(branch.status == .discarded)
    }
}
