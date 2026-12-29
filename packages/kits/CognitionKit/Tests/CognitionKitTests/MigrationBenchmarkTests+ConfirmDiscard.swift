// MigrationBenchmarkTests+ConfirmDiscard.swift
//
// The discard-only confirm step (`confirmDiscard`, I-4): discard once, the
// all-or-nothing refusal, unknown ids, duplicates, the empty list, sort order.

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

    @Test("confirmDiscard discards a disqualified branch once, then reports it already discarded")
    func confirmDiscardDiscardsDisqualifiedBranchOnce() async throws {
        // Acquire the lock: MigrationBenchmark.run emits. See the file comment in
        // MigrationBenchmarkTests.swift.
        try await withSharedCognitionLock {
            let (ledger, kit, handle) = await makeSeam()
            let recipe = ledger.recipe
            let out = try await recipe.run(input: mixedInput(), estate: handle, kit: kit)
            let dqID = try #require(out.comparisonReport.disqualified.first?.branchID)
            let dqBranch = try #require(await ledger.reads.branchHandle(for: dqID))
            // Precondition: run left the branch active and marked.
            #expect(dqBranch.status == .active)
            #expect(dqBranch.isDisqualified)

            let first = try await recipe.confirmDiscard(branchIDs: [dqID], reads: ledger.reads, now: confirmationNow)
            #expect(first == [MigrationDiscardOutcome(branchID: dqID, status: .discarded)])
            #expect(dqBranch.status == .discarded)
            #expect(dqBranch.disqualificationReason == nil)
            #expect(!dqBranch.isDisqualified)

            let second = try await recipe.confirmDiscard(branchIDs: [dqID], reads: ledger.reads, now: confirmationNow)
            #expect(second == [MigrationDiscardOutcome(branchID: dqID, status: .alreadyDiscarded)])
        }
    }

    @Test("confirmDiscard refuses the whole batch when a survivor is named")
    func confirmDiscardRefusesWholeBatchWhenSurvivorNamed() async throws {
        // Acquire the lock: MigrationBenchmark.run emits. See the file comment in
        // MigrationBenchmarkTests.swift.
        try await withSharedCognitionLock {
            let (ledger, kit, handle) = await makeSeam()
            let recipe = ledger.recipe
            let out = try await recipe.run(input: mixedInput(), estate: handle, kit: kit)
            let winnerID = try #require(out.comparisonReport.winnerBranchID)
            let dqID = try #require(out.comparisonReport.disqualified.first?.branchID)
            let dqBranch = try #require(await ledger.reads.branchHandle(for: dqID))

            // All-or-nothing: the disqualified id is valid, but the survivor is
            // refused, so the disqualified branch must not be discarded.
            await #expect {
                _ = try await recipe.confirmDiscard(
                    branchIDs: [dqID, winnerID], reads: ledger.reads, now: confirmationNow)
            } throws: { error in
                guard case RecipeError.userConfirmationRequired(let action) = error else { return false }
                return action == "discard branch \(winnerID.uuidString.lowercased()) that is not disqualified"
            }
            #expect(dqBranch.status == .active, "a refused batch must discard nothing")
            #expect(dqBranch.isDisqualified, "a refused batch must leave the marker in place")
        }
    }

    @Test("confirmDiscard refuses an unknown branch id")
    func confirmDiscardRefusesUnknownBranchID() async throws {
        let kit = GeniusLocusKit()
        let unknown = UUID()  // never derived by this kit
        await #expect {
            _ = try await MigrationBenchmark().confirmDiscard(
                branchIDs: [unknown], kit: kit, now: confirmationNow)
        } throws: { error in
            guard case RecipeError.userConfirmationRequired(let action) = error else { return false }
            return action == "discard unknown branch \(unknown.uuidString.lowercased())"
        }
    }

    @Test("confirmDiscard collapses duplicate ids to one outcome")
    func confirmDiscardCollapsesDuplicateIDs() async throws {
        // Acquire the lock: MigrationBenchmark.run emits. See the file comment in
        // MigrationBenchmarkTests.swift.
        try await withSharedCognitionLock {
            let (ledger, kit, handle) = await makeSeam()
            let recipe = ledger.recipe
            let out = try await recipe.run(input: mixedInput(), estate: handle, kit: kit)
            let dqID = try #require(out.comparisonReport.disqualified.first?.branchID)

            let outcomes = try await recipe.confirmDiscard(
                branchIDs: [dqID, dqID], reads: ledger.reads, now: confirmationNow)
            #expect(outcomes == [MigrationDiscardOutcome(branchID: dqID, status: .discarded)])
        }
    }

    @Test("confirmDiscard of an empty list returns no outcomes")
    func confirmDiscardEmptyListReturnsNoOutcomes() async throws {
        let kit = GeniusLocusKit()
        let outcomes = try await MigrationBenchmark().confirmDiscard(
            branchIDs: [], kit: kit, now: confirmationNow)
        #expect(outcomes.isEmpty)
    }

    @Test("confirmDiscard returns outcomes sorted by branch id string")
    func confirmDiscardSortsOutcomesByID() async throws {
        // Acquire the lock: MigrationBenchmark.run emits. See the file comment in
        // MigrationBenchmarkTests.swift.
        try await withSharedCognitionLock {
            let (ledger, kit, handle) = await makeSeam()
            let origin = ExternalCorpus(name: "src", entries: [
                ExternalEntry(id: "a", content: "alpha topic concerning felines", tags: []),
                ExternalEntry(id: "b", content: "beta topic concerning canines", tags: []),
            ])
            let input = MigrationBenchmark.Input(
                origin: origin,
                plans: [
                    plan("open", room: "r1", code: "000"),
                    MigrationPlan(
                        name: "sealedA", room: "r2", latticeCode: "100",
                        embeddingModelID: "test-v1", sensitivity: .restricted),
                    MigrationPlan(
                        name: "sealedB", room: "r3", latticeCode: "200",
                        embeddingModelID: "test-v1", sensitivity: .restricted),
                ], now: benchmarkNow)
            let recipe = ledger.recipe
            let out = try await recipe.run(input: input, estate: handle, kit: kit)
            let dqIDs = out.comparisonReport.disqualified.map(\.branchID)
            #expect(dqIDs.count == 2)

            // Pass the ids in reverse; the outcomes must come back sorted.
            let outcomes = try await recipe.confirmDiscard(
                branchIDs: Array(dqIDs.reversed()), reads: ledger.reads, now: confirmationNow)
            #expect(outcomes.map(\.branchID) == dqIDs.sorted { $0.uuidString < $1.uuidString })
            #expect(outcomes.allSatisfy { $0.status == .discarded })
        }
    }

    @Test("confirmDiscard passes the caller's instant to the branch's discard")
    func confirmDiscardPassesCallerInstantToBranch() async throws {
        try await withSharedCognitionLock {
            let ledger = await BranchLedger.make()
            let branch = ledger.derive("dq")
            try await branch.disqualify(reason: "lost a concept")
            // A fresh instant, equal to none of the shared test constants.
            let instant = Date(timeIntervalSince1970: 1_700_000_321.125)

            let outcomes = try await ledger.recipe.confirmDiscard(
                branchIDs: [branch.branchID], reads: ledger.reads, now: instant)
            #expect(outcomes == [MigrationDiscardOutcome(branchID: branch.branchID, status: .discarded)])
            #expect(branch.discardedAt == instant)
        }
    }
}
