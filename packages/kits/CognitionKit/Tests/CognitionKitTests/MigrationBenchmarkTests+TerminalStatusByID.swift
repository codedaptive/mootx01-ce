// MigrationBenchmarkTests+TerminalStatusByID.swift
//
// By-id and confirmDiscard refusals of branches in terminal status `won`, and
// the lowercase id text the refusals carry (R-115 V1-V3).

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

    // MARK: - Terminal-status refusals and lowercase id text

    @Test("by-id confirm refuses a Won loser before promoting the winner (R-115 V1)")
    func idBasedConfirmRefusesWonLoserBeforePromoting() async throws {
        // Acquire the lock: MigrationBenchmark.run emits. See the file comment in
        // MigrationBenchmarkTests.swift.
        try await withSharedCognitionLock {
            let (ledger, kit, handle) = await makeSeam()
            let recipe = ledger.recipe
            let out = try await recipe.run(input: cleanTrioInput(), estate: handle, kit: kit)
            let a = try #require(out.branchesByPlan["alpha"])
            let b = try #require(out.branchesByPlan["bravo"])
            let c = try #require(out.branchesByPlan["charlie"])

            // Promote A by id, so A is Won. B and C stay Active and clean.
            _ = try await recipe.confirmPromotion(
                winnerBranchID: a.branchID, discardBranchIDs: [], estate: handle, reads: ledger.reads, kit: kit, now: confirmationNow)
            #expect(a.status == .won)

            // Winner B names A (Won) and C (Active) as losers. The refusal must
            // name A, and must come before any promotion or discard.
            await #expect {
                _ = try await recipe.confirmPromotion(
                    winnerBranchID: b.branchID,
                    discardBranchIDs: [a.branchID, c.branchID],
                    estate: handle, reads: ledger.reads, kit: kit, now: confirmationNow)
            } throws: { error in
                guard case RecipeError.userConfirmationRequired(let action) = error else { return false }
                return action == "discard branch \(a.branchID.uuidString.lowercased()) in terminal status won"
            }
            #expect(b.status == .active, "a refused by-id call must not promote the winner")
            #expect(a.status == .won, "the Won loser must keep its status")
            #expect(c.status == .active, "a refused by-id call must not discard the Active loser")
        }
    }

    @Test("several Won ids are refused in sorted order, by id and by confirmDiscard (R-115 V2)")
    func severalWonIDsNameTheFirstSortedID() async throws {
        // Acquire the lock: MigrationBenchmark.run emits. See the file comment in
        // MigrationBenchmarkTests.swift.
        try await withSharedCognitionLock {
            let (ledger, kit, handle) = await makeSeam()
            let recipe = ledger.recipe
            let out = try await recipe.run(input: cleanTrioInput(), estate: handle, kit: kit)
            let wonOne = try #require(out.branchesByPlan["alpha"])
            let wonTwo = try #require(out.branchesByPlan["charlie"])
            let winner = try #require(out.branchesByPlan["bravo"])

            // Win two branches by id. The winner stays Active.
            for won in [wonOne, wonTwo] {
                _ = try await recipe.confirmPromotion(
                    winnerBranchID: won.branchID, discardBranchIDs: [], estate: handle, reads: ledger.reads, kit: kit, now: confirmationNow)
            }
            #expect(wonOne.status == .won)
            #expect(wonTwo.status == .won)

            // The first refused id in sorted order. Both ports sort by the id's
            // text, and the uppercase and lowercase forms order the same way.
            let sortedIDs = [wonOne.branchID, wonTwo.branchID]
                .sorted { $0.uuidString < $1.uuidString }
            let first = sortedIDs[0]
            let second = sortedIDs[1]
            let expected = "discard branch \(first.uuidString.lowercased()) in terminal status won"

            // Named out of order on purpose: the refusal must still name `first`.
            // The confirmDiscard check runs first, while both Won branches are
            // still Won. A refused call changes nothing, so the by-id call after it
            // sees the same state.
            await #expect {
                _ = try await recipe.confirmDiscard(
                    branchIDs: [second, first], reads: ledger.reads, now: confirmationNow)
            } throws: { error in
                guard case RecipeError.userConfirmationRequired(let action) = error else { return false }
                return action == expected
            }
            #expect(wonOne.status == .won, "a refused discard must leave the Won branches Won")
            #expect(wonTwo.status == .won, "a refused discard must leave the Won branches Won")

            await #expect {
                _ = try await recipe.confirmPromotion(
                    winnerBranchID: winner.branchID,
                    discardBranchIDs: [second, first],
                    estate: handle, reads: ledger.reads, kit: kit, now: confirmationNow)
            } throws: { error in
                guard case RecipeError.userConfirmationRequired(let action) = error else { return false }
                return action == expected
            }
            #expect(winner.status == .active, "a refused by-id call must not promote the winner")
        }
    }

    @Test("by-id unknown winner is named in lowercase (R-115 V3)")
    func unknownWinnerIsNamedInLowercase() async throws {
        let kit = GeniusLocusKit()
        let handle = makeTestHandle()
        let unknown = UUID()  // never derived by this kit
        await #expect {
            _ = try await MigrationBenchmark().confirmPromotion(
                winnerBranchID: unknown, discardBranchIDs: [], estate: handle, kit: kit, now: confirmationNow)
        } throws: { error in
            guard case RecipeError.userConfirmationRequired(let action) = error else { return false }
            return action == "promote unknown branch \(unknown.uuidString.lowercased())"
        }
    }

    @Test("by-id Won winner is named in lowercase (R-115 V3)")
    func wonWinnerIsNamedInLowercase() async throws {
        // Acquire the lock: MigrationBenchmark.run emits. See the file comment in
        // MigrationBenchmarkTests.swift.
        try await withSharedCognitionLock {
            let (ledger, kit, handle) = await makeSeam()
            let recipe = ledger.recipe
            let out = try await recipe.run(input: cleanTrioInput(), estate: handle, kit: kit)
            let a = try #require(out.branchesByPlan["alpha"])
            _ = try await recipe.confirmPromotion(
                winnerBranchID: a.branchID, discardBranchIDs: [], estate: handle, reads: ledger.reads, kit: kit, now: confirmationNow)
            #expect(a.status == .won)

            await #expect {
                _ = try await recipe.confirmPromotion(
                    winnerBranchID: a.branchID, discardBranchIDs: [], estate: handle, reads: ledger.reads, kit: kit, now: confirmationNow)
            } throws: { error in
                guard case RecipeError.userConfirmationRequired(let action) = error else { return false }
                return action == "promote branch \(a.branchID.uuidString.lowercased()) in terminal status won"
            }
        }
    }
}
