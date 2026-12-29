// MigrationBenchmarkTests+ByNameLoserRefusal.swift
//
// The by-name confirm refuses a Won or Merged loser with the by-id discard
// text, before anything changes (R-135).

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

    // MARK: - By-name confirm refuses a Won or Merged loser, as by-id does

    @Test("by-name confirm refuses a Merged loser with the terminal-status text (R-135)")
    func r135ByNameMergedLoserRefusesWithTerminalStatusText() async throws {
        // Acquire the lock: MigrationBenchmark.run emits. See the file comment in
        // MigrationBenchmarkTests.swift.
        try await withSharedCognitionLock {
            let (ledger, kit, handle) = await makeSeam()
            let recipe = ledger.recipe
            let out = try await recipe.run(input: cleanTrioInput(), estate: handle, kit: kit)
            let winner = try #require(out.branchesByPlan["alpha"])
            let loser = try #require(out.branchesByPlan["bravo"])

            // Merge one row out of B, which leaves B Merged. A stays Active.
            try await mergeOneRow(from: loser, ledger: ledger)
            #expect(loser.status == .merged)
            #expect(winner.status == .active)

            // By name, A is the winner and the Merged B is a loser. The refusal
            // names B, and it runs before any promote or discard.
            await #expect {
                try await recipe.confirmPromotion(
                    winnerPlanName: "alpha", output: out, estate: handle, kit: kit, now: confirmationNow)
            } throws: { error in
                guard case RecipeError.userConfirmationRequired(let action) = error else { return false }
                return action == "discard branch \(loser.branchID.uuidString.lowercased()) in terminal status merged"
            }
        }
    }

    @Test("a by-name refusal leaves every branch status unchanged (R-135)")
    func r135ByNameRefusalLeavesEveryBranchStatusUnchanged() async throws {
        // Acquire the lock: MigrationBenchmark.run emits. See the file comment in
        // MigrationBenchmarkTests.swift.
        try await withSharedCognitionLock {
            let (ledger, kit, handle) = await makeSeam()
            let recipe = ledger.recipe
            let out = try await recipe.run(input: cleanTrioInput(), estate: handle, kit: kit)
            let a = try #require(out.branchesByPlan["alpha"])
            let b = try #require(out.branchesByPlan["bravo"])
            let c = try #require(out.branchesByPlan["charlie"])

            // Promote B by id with no discards. B becomes Won. A and C stay Active.
            _ = try await recipe.confirmPromotion(
                winnerBranchID: b.branchID, discardBranchIDs: [], estate: handle, reads: ledger.reads, kit: kit, now: confirmationNow)
            #expect(b.status == .won)

            // By name, A is the winner and the Won B is refused. The refusal must
            // leave all three branches as they were.
            await #expect {
                try await recipe.confirmPromotion(
                    winnerPlanName: "alpha", output: out, estate: handle, kit: kit, now: confirmationNow)
            } throws: { error in
                guard case RecipeError.userConfirmationRequired(let action) = error else { return false }
                return action == "discard branch \(b.branchID.uuidString.lowercased()) in terminal status won"
            }
            #expect(a.status == .active, "a refused by-name confirm must not promote the winner")
            #expect(b.status == .won, "the Won loser must keep its status")
            #expect(c.status == .active, "a refused by-name confirm must not discard the Active loser")
        }
    }
}
