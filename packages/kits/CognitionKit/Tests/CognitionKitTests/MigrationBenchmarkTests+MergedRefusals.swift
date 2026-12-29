// MigrationBenchmarkTests+MergedRefusals.swift
//
// By-id and confirmDiscard: a named Active survivor is still discarded, and a
// Merged loser or winner is refused with its lowercase id (R-115 V4, R-115).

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

    @Test("by-id confirm still discards a named Active survivor that is not disqualified (R-115 V4)")
    func idBasedConfirmDiscardsNamedActiveSurvivor() async throws {
        // Acquire the lock: MigrationBenchmark.run emits. See the file comment in
        // MigrationBenchmarkTests.swift.
        try await withSharedCognitionLock {
            let (ledger, kit, handle) = await makeSeam()
            let recipe = ledger.recipe
            let out = try await recipe.run(input: cleanTrioInput(), estate: handle, kit: kit)
            let b = try #require(out.branchesByPlan["bravo"])
            let c = try #require(out.branchesByPlan["charlie"])
            // Precondition: C is Active and not disqualified, so the refusal rules
            // must leave it alone and the discard pass must release it.
            #expect(c.status == .active)
            #expect(!c.isDisqualified)

            let outcomes = try await recipe.confirmPromotion(
                winnerBranchID: b.branchID, discardBranchIDs: [c.branchID],
                estate: handle, reads: ledger.reads, kit: kit, now: confirmationNow)
            #expect(outcomes == [MigrationDiscardOutcome(branchID: c.branchID, status: .discarded)])
            #expect(c.status == .discarded)
            #expect(b.status == .won)
        }
    }

    @Test("by-id confirm refuses a Merged loser and names it in lowercase (R-115)")
    func idBasedConfirmRefusesMergedLoser() async throws {
        // Acquire the lock: MigrationBenchmark.run emits. See the file comment in
        // MigrationBenchmarkTests.swift.
        try await withSharedCognitionLock {
            let (ledger, kit, handle) = await makeSeam()
            let recipe = ledger.recipe
            let out = try await recipe.run(input: cleanTrioInput(), estate: handle, kit: kit)
            let winner = try #require(out.branchesByPlan["bravo"])
            let merged = try await makeMergedBranch(ledger: ledger)
            #expect(merged.status == .merged)

            await #expect {
                _ = try await recipe.confirmPromotion(
                    winnerBranchID: winner.branchID,
                    discardBranchIDs: [merged.branchID],
                    estate: handle, reads: ledger.reads, kit: kit, now: confirmationNow)
            } throws: { error in
                guard case RecipeError.userConfirmationRequired(let action) = error else { return false }
                return action == "discard branch \(merged.branchID.uuidString.lowercased()) in terminal status merged"
            }
            #expect(winner.status == .active, "a refused by-id call must not promote the winner")
            #expect(merged.status == .merged, "the Merged loser must keep its status")
        }
    }

    @Test("by-id confirm refuses a Merged winner and names it in lowercase (R-115)")
    func idBasedConfirmRefusesMergedWinner() async throws {
        // Acquire the lock: MigrationBenchmark.run emits. See the file comment in
        // MigrationBenchmarkTests.swift.
        try await withSharedCognitionLock {
            let (ledger, kit, handle) = await makeSeam()
            let recipe = ledger.recipe
            _ = try await recipe.run(input: cleanTrioInput(), estate: handle, kit: kit)
            let merged = try await makeMergedBranch(ledger: ledger)
            #expect(merged.status == .merged)

            await #expect {
                _ = try await recipe.confirmPromotion(
                    winnerBranchID: merged.branchID, discardBranchIDs: [],
                    estate: handle, reads: ledger.reads, kit: kit, now: confirmationNow)
            } throws: { error in
                guard case RecipeError.userConfirmationRequired(let action) = error else { return false }
                return action == "promote branch \(merged.branchID.uuidString.lowercased()) in terminal status merged"
            }
        }
    }

    @Test("confirmDiscard refuses a Merged branch and names it in lowercase (R-115)")
    func confirmDiscardRefusesMergedBranch() async throws {
        // Acquire the lock: MigrationBenchmark.run emits. See the file comment in
        // MigrationBenchmarkTests.swift.
        try await withSharedCognitionLock {
            let (ledger, kit, handle) = await makeSeam()
            let recipe = ledger.recipe
            _ = try await recipe.run(input: cleanTrioInput(), estate: handle, kit: kit)
            let merged = try await makeMergedBranch(ledger: ledger)
            #expect(merged.status == .merged)

            await #expect {
                _ = try await recipe.confirmDiscard(branchIDs: [merged.branchID], reads: ledger.reads, now: confirmationNow)
            } throws: { error in
                guard case RecipeError.userConfirmationRequired(let action) = error else { return false }
                return action == "discard branch \(merged.branchID.uuidString.lowercased()) in terminal status merged"
            }
            #expect(merged.status == .merged, "a refused discard must leave the Merged branch merged")
        }
    }
}
