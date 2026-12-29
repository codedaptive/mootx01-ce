import Foundation
import GeniusLocusKit
import IntellectusLib
import LocusKit
import NeuronKit

extension MigrationBenchmark {
    /// The concurrent unit of `run`: derive one plan's COW branch,
    /// populate it from the pre-filtered migratable entries, benchmark it,
    /// and compute its lost-concept set. It touches no recipe state, so it
    /// runs safely inside the task group. `static` so the task closure
    /// captures no `self`.
    ///
    /// `migratable` and `dropped` are plan-independent, computed once by
    /// `run`, and passed in so no content filtering repeats per plan.
    /// `deriveBranch` is the recipe's `deriveBranchHook`.
    static func processPlan(
        _ plan: MigrationPlan,
        migratable: [ExternalEntry],
        dropped: [String],
        originName: String,
        estate: EstateHandle,
        kit: GeniusLocusKit,
        deriveBranch: RecipeHooks.DeriveBranch,
        now: Date
    ) async throws -> PlanResult {
        // Derive a COW branch for this plan (parent untouched, I-15).
        let branch = try await deriveBranch(plan.name, estate, kit, now)

        // Populate the branch from the pre-filtered migratable entries.
        // Captures into one branch are serialized by its actor, so the
        // parallelism is across branches, not within one.
        var correlated: [ExternalEntry] = []
        correlated.reserveCapacity(migratable.count)
        for entry in migratable {
            let frame = LocusKit.CaptureFrame(
                content: entry.content,
                channel: .typed,
                room: plan.room,
                latticeAnchor: LocusKit.LatticeAnchor.udc(plan.latticeCode),
                addedBy: "migration-\(plan.name)",
                embeddingModelID: plan.embeddingModelID,
                sensitivity: plan.sensitivity)
            let drawer = try await branch.capture(frame, now: now)
            // Correlate the benchmark id to the MINTED drawer id so the
            // benchmark's identity compare is meaningful.
            correlated.append(ExternalEntry(
                id: drawer.id, content: entry.content, tags: entry.tags))
        }

        let corpus = ExternalCorpus(
            name: "\(originName)#\(plan.name)", entries: correlated)
        let report = try await NeuronKit.benchmark(
            branch: branch, against: corpus, now: now)

        // lost = never-captured (dropped) ∪ captured-but-unrecallable
        // (benchmark notFound), via `MigrationRanking.lostConcepts`.
        let lost = MigrationRanking.lostConcepts(
            dropped: dropped, notFound: report.notFoundInBranch)
        return PlanResult(
            planName: plan.name, branch: branch, report: report, lost: lost)
    }

    /// The result of processing one plan concurrently. `any BranchHandle`
    /// is `Sendable`, so this value crosses the task-group boundary.
    /// Carrier from `processPlan` to the serial merge in `run`.
    struct PlanResult: Sendable {
        let planName: String
        let branch: any BranchHandle
        let report: BenchmarkReport
        let lost: [String]
    }
}
