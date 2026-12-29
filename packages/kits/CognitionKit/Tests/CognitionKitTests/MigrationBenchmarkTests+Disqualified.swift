// MigrationBenchmarkTests+Disqualified.swift
//
// The disqualified-branch marker on the ledger seam: `run` marks and never
// discards, the by-id confirm discards a named disqualified loser, and the
// report's disqualified entry names the marked branch.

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

    /// The reason text the tests pin on a disqualified branch's marker:
    /// "silentConceptLoss: lost <N> concept(s): <ids joined by ', '>".
    private func expectedReason(_ lost: [String]) -> String {
        "silentConceptLoss: lost \(lost.count) concept(s): \(lost.joined(separator: ", "))"
    }

    @Test("run marks the disqualified branch and leaves the survivor unmarked")
    func runMarksDisqualifiedBranchAndLeavesSurvivorUnmarked() async throws {
        // Acquire the lock: MigrationBenchmark.run emits. See the file comment in
        // MigrationBenchmarkTests.swift.
        try await withSharedCognitionLock {
            let (ledger, kit, handle) = await makeSeam()
            let recipe = ledger.recipe
            let out = try await recipe.run(input: mixedInput(), estate: handle, kit: kit)

            // Precondition for everything below: one survivor, one disqualified plan.
            #expect(out.comparisonReport.disqualified.map(\.planName) == ["sealed"])
            #expect(out.comparisonReport.winnerPlanName == "open")
            let dq = try #require(out.comparisonReport.disqualified.first)
            #expect(dq.lostConcepts.count == 2)

            // run marks the disqualified branch and does not discard it. The
            // marker carries the typed reason. The lost ids are minted drawer ids,
            // so the expected literal is built from the report's own lost set.
            let dqBranch = try #require(await ledger.reads.branchHandle(for: dq.branchID))
            #expect(dqBranch.status == .active)
            #expect(dqBranch.isDisqualified)
            #expect(dqBranch.disqualificationReason == expectedReason(dq.lostConcepts))

            // The survivor is untouched: active and unmarked.
            let survivor = try #require(out.branchesByPlan["open"])
            #expect(survivor.status == .active)
            #expect(!survivor.isDisqualified)
            #expect(survivor.disqualificationReason == nil)
        }
    }

    @Test("id-based confirm reports a disqualified loser as discarded")
    func idBasedConfirmReportsDisqualifiedLoserAsDiscarded() async throws {
        // Acquire the lock: MigrationBenchmark.run emits. See the file comment in
        // MigrationBenchmarkTests.swift.
        try await withSharedCognitionLock {
            let (ledger, kit, handle) = await makeSeam()
            let recipe = ledger.recipe
            let out = try await recipe.run(input: mixedInput(), estate: handle, kit: kit)
            let winnerID = try #require(out.comparisonReport.winnerBranchID)
            let dqID = try #require(out.comparisonReport.disqualified.first?.branchID)

            // The clean survivor is the winner; the disqualified id is named as a
            // loser. The confirm discards that loser and reports its outcome.
            let outcomes = try await recipe.confirmPromotion(
                winnerBranchID: winnerID,
                discardBranchIDs: [dqID],
                estate: handle, reads: ledger.reads, kit: kit, now: confirmationNow)

            #expect(outcomes == [MigrationDiscardOutcome(branchID: dqID, status: .discarded)])
            let dqBranch = try #require(await ledger.reads.branchHandle(for: dqID))
            #expect(dqBranch.status == .discarded)
            #expect(!dqBranch.isDisqualified)
        }
    }

    @Test("id-based confirm collapses duplicate ids to one outcome per distinct id")
    func idBasedConfirmCollapsesDuplicateIDs() async throws {
        // Acquire the lock: MigrationBenchmark.run emits. See the file comment in
        // MigrationBenchmarkTests.swift.
        try await withSharedCognitionLock {
            let (ledger, kit, handle) = await makeSeam()
            let recipe = ledger.recipe
            let out = try await recipe.run(input: mixedInput(), estate: handle, kit: kit)
            let winnerID = try #require(out.comparisonReport.winnerBranchID)
            let dqID = try #require(out.comparisonReport.disqualified.first?.branchID)

            // Each id is named twice. The confirm reports one outcome per distinct
            // id, in uuidString order, so the expected list is sorted the same way.
            let outcomes = try await recipe.confirmPromotion(
                winnerBranchID: winnerID,
                discardBranchIDs: [dqID, dqID, winnerID, winnerID],
                estate: handle, reads: ledger.reads, kit: kit, now: confirmationNow)

            let expected = [
                MigrationDiscardOutcome(branchID: dqID, status: .discarded),
                MigrationDiscardOutcome(branchID: winnerID, status: .winnerSkipped),
            ].sorted { $0.branchID.uuidString < $1.branchID.uuidString }
            #expect(outcomes == expected)
            let dqBranch = try #require(await ledger.reads.branchHandle(for: dqID))
            #expect(dqBranch.status == .discarded)
        }
    }

    @Test("report disqualified entry carries the branch id and the literal reason")
    func reportDisqualifiedEntryCarriesBranchIDAndLiteralReason() async throws {
        // Acquire the lock: MigrationBenchmark.run emits. See the file comment in
        // MigrationBenchmarkTests.swift.
        try await withSharedCognitionLock {
            let (ledger, kit, handle) = await makeSeam()
            let origin = ExternalCorpus(name: "src", entries: [
                ExternalEntry(id: "good", content: "a perfectly valid concept", tags: []),
                ExternalEntry(id: "blank", content: "   ", tags: []),
            ])
            let input = MigrationBenchmark.Input(
                origin: origin, plans: [plan("only", room: "r1", code: "000")], now: benchmarkNow)
            let out = try await ledger.recipe.run(input: input, estate: handle, kit: kit)

            let dq = try #require(out.comparisonReport.disqualified.first)
            let planBranch = try #require(out.branchesByPlan["only"])
            // The entry names the branch the run created for the plan, and that
            // branch is the one the run marked.
            #expect(dq.branchID == planBranch.branchID)
            let marked = try #require(await ledger.reads.branchHandle(for: dq.branchID))
            #expect(marked.isDisqualified)
            #expect(dq.reason == "silentConceptLoss: lost 1 concept(s): blank")

            // `reason` is computed, not a Codable key: the encoded entry carries
            // exactly the stored fields.
            let encoded = try JSONEncoder().encode(dq)
            let object = try JSONSerialization.jsonObject(with: encoded) as? [String: Any] ?? [:]
            #expect(Set(object.keys) == ["branchID", "planName", "lostConcepts"])
        }
    }
}
