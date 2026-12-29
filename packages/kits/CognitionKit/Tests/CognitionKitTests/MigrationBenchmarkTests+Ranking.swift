// MigrationBenchmarkTests+Ranking.swift
// Over 150 lines: one section's three end-to-end tests; the small-files rule starts a new test file past 300 lines.
//
// MigrationBenchmark end-to-end runs on a live estate: caller `now` on branch
// rows, a clean corpus that ranks and promotes, and an empty-content entry
// that disqualifies its plan.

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

    /// Swift twin of Rust `ck_live_ms_now_reaches_branch_rows_unchanged`.
    // slow: end-to-end product validation (live estate, FDC build)
    @Test("live now reaches branch rows unchanged")
    func liveNowReachesBranchRowsUnchanged() async throws {
        try await withSharedCognitionLock {
            let (kit, handle) = try await makeEstate()
            // The seed has its own instant, distinct from the benchmark instant.
            let seed = Date(timeIntervalSince1970: 1_600_000_000)
            let frame = LocusKit.CaptureFrame(
                content: "parent seed row", channel: .typed, room: "r1",
                latticeAnchor: LocusKit.LatticeAnchor.udc("000"),
                addedBy: "seed", embeddingModelID: "test-v1")
            _ = try await kit.capture(handle, frame, now: seed)

            let origin = ExternalCorpus(name: "src", entries: [
                ExternalEntry(id: "a", content: "migrated entry", tags: []),
            ])
            let input = MigrationBenchmark.Input(
                origin: origin, plans: [plan("flat", room: "r1", code: "000")], now: benchmarkNow)
            let out = try await MigrationBenchmark().run(input: input, estate: handle, kit: kit)
            let branch = try #require(out.branchesByPlan["flat"])
            // `.full` hydration: the default `.structured` level reads no content blob,
            // and the rows are told apart by content.
            let rows = try await branch.recall(
                LocusKit.RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .full), now: benchmarkNow)

            #expect(rows.count == 2)
            let snapshot = try #require(rows.first { $0.content == "parent seed row" })
            #expect(snapshot.filedAt == benchmarkNow)
            #expect(snapshot.eventTime == seed)
            let migrated = try #require(rows.first { $0.content == "migrated entry" })
            #expect(migrated.filedAt == benchmarkNow)
            #expect(migrated.eventTime == benchmarkNow)
        }
    }

    // slow: end-to-end product validation (live estate, FDC build)
    @Test("clean corpus: both plans survive and rank")
    func cleanCorpusBothPlansSurviveAndRank() async throws {
        // Acquire the lock: MigrationBenchmark.run emits cognitionkit.recipe.run
        // to Intellectus. A concurrent telemetry test with the singleton enabled
        // would count this test's emissions in its capturing sink. See the file
        // comment in MigrationBenchmarkTests.swift.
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

            // No silent loss: both plans captured both concepts.
            #expect(out.comparisonReport.disqualified.isEmpty)
            #expect(out.comparisonReport.rankings.count == 2)
            #expect(out.comparisonReport.winnerPlanName != nil)
            #expect(out.benchmarkReports.count == 2)
            // Every captured concept is recallable → no notFound on any branch.
            for report in out.benchmarkReports {
                #expect(report.notFoundInBranch.isEmpty)
            }

            // Gated promotion: promote the winner, discard the loser.
            let winnerName = try #require(out.comparisonReport.winnerPlanName)
            try await recipe.confirmPromotion(
                winnerPlanName: winnerName, output: out, estate: handle, kit: kit, now: confirmationNow)

            let winner = try #require(out.branchesByPlan[winnerName])
            #expect(winner.status == .won)
            for (planName, branch) in out.branchesByPlan where planName != winnerName {
                #expect(branch.status == .discarded)
            }
        }
    }

    // slow: end-to-end product validation (live estate, FDC build)
    @Test("empty-content entry disqualifies plan")
    func emptyContentEntryDisqualifiesPlan() async throws {
        // Acquire the lock: MigrationBenchmark.run emits. See the file comment in
        // MigrationBenchmarkTests.swift.
        try await withSharedCognitionLock {
            let (kit, handle) = try await makeEstate()
            let origin = ExternalCorpus(name: "src", entries: [
                ExternalEntry(id: "good", content: "a perfectly valid concept", tags: []),
                ExternalEntry(id: "blank", content: "   ", tags: []),  // unmigratable
            ])
            let input = MigrationBenchmark.Input(
                origin: origin, plans: [plan("only", room: "r1", code: "000")], now: benchmarkNow)

            let recipe = MigrationBenchmark()
            let out = try await recipe.run(input: input, estate: handle, kit: kit)

            // The empty-content concept is a silent loss → plan disqualified.
            #expect(out.comparisonReport.disqualified.count == 1)
            #expect(out.comparisonReport.rankings.isEmpty)
            #expect(out.comparisonReport.winnerPlanName == nil)
            let dq = out.comparisonReport.disqualified[0]
            #expect(dq.planName == "only")
            #expect(dq.lostConcepts.contains("blank"))

            // C-5: promoting a disqualified plan throws silentConceptLoss.
            await #expect {
                try await recipe.confirmPromotion(
                    winnerPlanName: "only", output: out, estate: handle, kit: kit, now: confirmationNow)
            } throws: { error in
                guard case RecipeError.silentConceptLoss = error else { return false }
                return true
            }

            // C-5: run does not discard the disqualified branch. It
            // stays active and carries the typed reason, which the by-id confirm
            // reads through GLK. A caller that replays the branch id with no
            // disqualification claim is refused, and the refusal leaves the
            // branch active and marked. A successful promotion would add the
            // captured "good" drawer to the parent, so an unchanged parent count
            // shows the refusal wrote nothing.
            let dqBranch = try #require(await kit.branchHandle(for: dq.branchID))
            #expect(dqBranch.status == .active)
            #expect(dqBranch.isDisqualified)
            #expect(dqBranch.disqualificationReason == "silentConceptLoss: lost 1 concept(s): blank")

            let parentFrame = LocusKit.RecallFrame(filterChain: [.unconfirmed])
            let parentBefore = try await kit.recall(handle, parentFrame, now: confirmationNow).count
            await #expect {
                try await recipe.confirmPromotion(
                    winnerBranchID: dq.branchID,
                    discardBranchIDs: [],
                    estate: handle, kit: kit, now: confirmationNow)
            } throws: { error in
                guard case RecipeError.silentConceptLoss(let branchID, _) = error else { return false }
                return branchID == dq.branchID
            }
            #expect(dqBranch.status == .active, "the refused promotion must leave the branch active")
            #expect(dqBranch.isDisqualified, "the refused promotion must leave the disqualification marker in place")
            let parentAfter = try await kit.recall(handle, parentFrame, now: confirmationNow).count
            #expect(parentAfter == parentBefore, "the refused promotion must not write to the parent estate")
        }
    }
}
