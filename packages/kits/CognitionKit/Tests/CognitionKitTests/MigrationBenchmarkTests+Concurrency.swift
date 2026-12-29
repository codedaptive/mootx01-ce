// MigrationBenchmarkTests+Concurrency.swift
//
// Duplicate plan names are refused, and the concurrent plan loop ranks the
// same way as a serial run.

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

    // MARK: - Concurrency + robustness improvements

    @Test("duplicate plan names are rejected")
    func duplicatePlanNamesAreRejected() async throws {
        let kit = GeniusLocusKit()
        let handle = makeTestHandle()
        let origin = ExternalCorpus(name: "src", entries: [
            ExternalEntry(id: "a", content: "anything at all", tags: []),
        ])
        let input = MigrationBenchmark.Input(
            origin: origin,
            plans: [
                plan("same", room: "r1", code: "000"),
                plan("same", room: "r2", code: "100"),  // duplicate name
            ], now: benchmarkNow)
        await #expect(throws: RecipeError.duplicatePlanName("same")) {
            try await MigrationBenchmark().run(input: input, estate: handle, kit: kit)
        }
    }

    @Test("parallel run is deterministic across many plans")
    func parallelRunIsDeterministicAcrossManyPlans() async throws {
        // Acquire the lock: MigrationBenchmark.run emits. See the file comment in
        // MigrationBenchmarkTests.swift.
        // Note: this test calls run() TWICE; both are inside the lock so
        // neither run can race with a telemetry test's capturing sink.
        try await withSharedCognitionLock {
            // The plan loop now runs concurrently. The result must be
            // identical to a serial run: every plan benchmarks its own clean
            // corpus, all survive, and the winner + ranking order are stable
            // (score desc, ties by plan name asc) regardless of which task
            // finished first. Four plans exercise the task group.
            let (ledger, kit, handle) = await makeSeam()
            let origin = ExternalCorpus(name: "src", entries: [
                ExternalEntry(id: "a", content: "alpha concerning felines", tags: []),
                ExternalEntry(id: "b", content: "beta concerning canines", tags: []),
                ExternalEntry(id: "c", content: "gamma concerning equines", tags: []),
            ])
            let input = MigrationBenchmark.Input(
                origin: origin,
                plans: [
                    plan("delta", room: "r1", code: "000"),
                    plan("alpha", room: "r2", code: "100"),
                    plan("charlie", room: "r3", code: "200"),
                    plan("bravo", room: "r4", code: "300"),
                ], now: benchmarkNow)
            let recipe = ledger.recipe
            let out = try await recipe.run(input: input, estate: handle, kit: kit)

            // All four clean plans survive; none disqualified.
            #expect(out.comparisonReport.disqualified.isEmpty)
            #expect(out.comparisonReport.rankings.count == 4)
            #expect(out.benchmarkReports.count == 4)
            #expect(out.branchesByPlan.count == 4)

            // All four branches are distinct, live handles.
            let branchIDs = Set(out.branchesByPlan.values.map(\.branchID))
            #expect(branchIDs.count == 4)

            // Determinism: equal scores ⇒ tie-break by plan name ascending.
            // With identical clean corpora every score ties, so the ranking
            // must be alphabetical by plan name.
            let ranked = out.comparisonReport.rankings.map(\.planName)
            #expect(ranked == ["alpha", "bravo", "charlie", "delta"])
            #expect(out.comparisonReport.winnerPlanName == "alpha")

            // Run again — the winner is stable across independent concurrent runs.
            let out2 = try await recipe.run(input: input, estate: handle, kit: kit)
            #expect(out2.comparisonReport.rankings.map(\.planName) == ["alpha", "bravo", "charlie", "delta"])
        }
    }
}
