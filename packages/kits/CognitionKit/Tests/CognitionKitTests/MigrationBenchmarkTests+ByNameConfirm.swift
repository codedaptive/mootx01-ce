// MigrationBenchmarkTests+ByNameConfirm.swift
//
// The by-name confirm checks the winner's own status before promoting: a
// discarded, Won or Merged winner is refused (R-131).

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

    // MARK: - By-name confirm checks the winner's status before promoting

    @Test("by-name confirm refuses a discarded winner with silentConceptLoss (R-131)")
    func r131ByNameDiscardedWinnerRefusesWithSilentConceptLoss() async throws {
        // Acquire the lock: MigrationBenchmark.run emits. See the file comment in
        // MigrationBenchmarkTests.swift.
        try await withSharedCognitionLock {
            let (ledger, kit, handle) = await makeSeam()
            let recipe = ledger.recipe
            let out = try await recipe.run(input: cleanTrioInput(), estate: handle, kit: kit)
            let winner = try #require(out.branchesByPlan["bravo"])
            // The plan is clean, so the C-13 report guard does not refuse it. Only
            // the winner's own status can. Discard the branch directly, as a
            // confirmed discard would.
            try await winner.discard(now: branchSetupNow)
            #expect(winner.status == .discarded)

            await #expect {
                try await recipe.confirmPromotion(
                    winnerPlanName: "bravo", output: out, estate: handle, kit: kit, now: confirmationNow)
            } throws: { error in
                guard case RecipeError.silentConceptLoss(let branchID, let lost) = error else { return false }
                return branchID == winner.branchID && lost.isEmpty
            }
            #expect(winner.status == .discarded, "a refused by-name confirm must leave the discarded winner discarded")
        }
    }

    @Test("by-name confirm refuses a Won winner with userConfirmationRequired (R-131)")
    func r131ByNameWonWinnerRefusesWithTerminalStatusText() async throws {
        // Acquire the lock: MigrationBenchmark.run emits. See the file comment in
        // MigrationBenchmarkTests.swift.
        try await withSharedCognitionLock {
            let (ledger, kit, handle) = await makeSeam()
            let recipe = ledger.recipe
            let out = try await recipe.run(input: cleanTrioInput(), estate: handle, kit: kit)
            let winner = try #require(out.branchesByPlan["alpha"])

            // The first by-name confirm promotes alpha, so its branch becomes Won.
            try await recipe.confirmPromotion(
                winnerPlanName: "alpha", output: out, estate: handle, kit: kit, now: confirmationNow)
            #expect(winner.status == .won)

            // Confirming the same name again must refuse before any second promote.
            await #expect {
                try await recipe.confirmPromotion(
                    winnerPlanName: "alpha", output: out, estate: handle, kit: kit, now: confirmationNow)
            } throws: { error in
                guard case RecipeError.userConfirmationRequired(let action) = error else { return false }
                return action == "promote branch \(winner.branchID.uuidString.lowercased()) in terminal status won"
            }
            #expect(winner.status == .won, "a refused by-name confirm must leave the Won winner Won")
        }
    }

    @Test("by-name confirm refuses a Merged winner with userConfirmationRequired (R-131)")
    func r131ByNameMergedWinnerRefusesWithTerminalStatusText() async throws {
        // This test never calls run(), so it emits no recipe telemetry and does
        // not take the lock (same as idBasedConfirmRefusesDiscardedBranch).
        let (ledger, kit, handle) = await makeSeam()
        let merged = try await makeMergedBranch(ledger: ledger)
        #expect(merged.status == .merged)

        // A synthetic Output: one branch under a plan name, and a report that
        // disqualifies nothing. Only the winner's own status can refuse this call.
        let out = MigrationBenchmark.Output(
            benchmarkReports: [],
            comparisonReport: MigrationComparisonReport(
                winnerBranchID: nil, winnerPlanName: nil,
                rankings: [], disqualified: []),
            branchesByPlan: ["merged": merged])

        await #expect {
            try await ledger.recipe.confirmPromotion(
                winnerPlanName: "merged", output: out, estate: handle, kit: kit, now: confirmationNow)
        } throws: { error in
            guard case RecipeError.userConfirmationRequired(let action) = error else { return false }
            return action == "promote branch \(merged.branchID.uuidString.lowercased()) in terminal status merged"
        }
        #expect(merged.status == .merged, "a refused by-name confirm must leave the Merged winner merged")
    }
}
