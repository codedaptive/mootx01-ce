// MigrationBenchmark+Run.swift
//
// Over 150 lines: this file holds the single method `run`, whose body alone
// is longer than that. The body is one sequential flow and is kept whole in
// one method rather than split into helpers.

import Foundation
import GeniusLocusKit
import IntellectusLib
import LocusKit
import NeuronKit

extension MigrationBenchmark {
    /// Compare the plans: derive and benchmark one branch per plan, rank the
    /// survivors, and mark each disqualified plan's branch with its reason.
    ///
    /// `run` neither promotes nor discards. A disqualified branch stays active
    /// with its rows and carries the reason through `BranchHandle.disqualify`.
    /// Promotion and discard are the confirmed steps that follow.
    ///
    /// - Throws: the capability-gate error from `verifyCapabilities`;
    ///   `RecipeError.insufficientBranches` for an empty plan list;
    ///   `RecipeError.tooManyPlans` or `RecipeError.tooManyOriginEntries` past
    ///   the fan-out bounds; `RecipeError.duplicatePlanName` for a repeated
    ///   plan name.
    public func run(
        input: Input,
        estate: EstateHandle,
        kit: GeniusLocusKit
    ) async throws -> Output {
        // Spec B-5: capability gate before any substrate touch.
        try verifyCapabilities(required: requiredCapabilities)
        guard !input.plans.isEmpty else {
            throw RecipeError.insufficientBranches(minimum: 1, provided: 0)
        }
        // DoS bounds (see maxPlans/maxOriginEntries): refuse an over-large
        // fan-out before deriving any branch, so a large plans/entries array
        // cannot spike CPU/memory or fill the branch registry.
        guard input.plans.count <= Self.maxPlans else {
            throw RecipeError.tooManyPlans(count: input.plans.count, maximum: Self.maxPlans)
        }
        guard input.origin.entries.count <= Self.maxOriginEntries else {
            throw RecipeError.tooManyOriginEntries(
                count: input.origin.entries.count, maximum: Self.maxOriginEntries)
        }
        // Plan names key the branch map and the confirm step; a duplicate
        // would silently collide (last wins) and leak a derived branch.
        // Reject it up front so the failure is explicit.
        if let dup = MigrationRanking.firstDuplicate(input.plans.map(\.name)) {
            throw RecipeError.duplicatePlanName(dup)
        }

        // The start metric fires only after the precondition checks, so it
        // marks a run that will execute. Its `ts` is the caller's `now` in
        // epoch seconds; no clock is read.
        let startTs = input.now.timeIntervalSince1970
        // Emits cognitionkit.recipe.run "start". The paired "complete" event
        // reports input.plans.count as its step count.
        emitRecipeStart(name: name, ts: startTs)

        // One caller instant files each branch's snapshot and migrated rows
        // and stamps each benchmark's evaluatedAt. Snapshot copies keep their
        // source eventTime.
        let now = input.now

        // Partition the origin ONCE, before the per-plan fan-out. Migratable
        // (non-empty content) vs dropped depends only on the origin, not on
        // the plan. Each plan's lost set is droppedIDs ∪ its own benchmark
        // notFound.
        var migratableEntries: [ExternalEntry] = []
        migratableEntries.reserveCapacity(input.origin.entries.count)
        var droppedIDs: [String] = []
        for entry in input.origin.entries {
            if entry.content.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                droppedIDs.append(entry.id)
            } else {
                migratableEntries.append(entry)
            }
        }
        let originName = input.origin.name
        // Bind the finished partitions to immutable `let`s before the task
        // group. Capturing a mutable `var` in the concurrent tasks would risk
        // a data race under Swift 6 strict concurrency. Every plan reads them.
        let migratable = migratableEntries
        let dropped = droppedIDs

        // Per-plan work runs concurrently, up to `maxPlanConcurrency` at a
        // time. Each plan derives its own COW branch, an independent in-memory
        // estate that shares nothing with the others until the ranking merge
        // below. The GLK actor serializes branch-registry mutation. Determinism
        // holds because the ranking is a pure sort over the collected results,
        // and the C-13 gate and tie-break run in the serial merge, not in the
        // concurrent tasks.
        var resultsByName: [String: PlanResult] = [:]
        resultsByName.reserveCapacity(input.plans.count)
        let plans = input.plans
        let derive = deriveBranchHook
        let window = min(Self.maxPlanConcurrency, plans.count)
        try await withThrowingTaskGroup(of: PlanResult.self) { group in
            // Sliding window: prime `window` tasks, then admit one more per
            // completion. Concurrency stays at or below `window`.
            var next = 0
            while next < window {
                let plan = plans[next]
                group.addTask {
                    try await Self.processPlan(
                        plan, migratable: migratable, dropped: dropped,
                        originName: originName, estate: estate, kit: kit,
                        deriveBranch: derive, now: now)
                }
                next += 1
            }
            while let result = try await group.next() {
                resultsByName[result.planName] = result
                if next < plans.count {
                    let plan = plans[next]
                    group.addTask {
                        try await Self.processPlan(
                            plan, migratable: migratable, dropped: dropped,
                            originName: originName, estate: estate, kit: kit,
                        deriveBranch: derive, now: now)
                    }
                    next += 1
                }
            }
        }

        // Deterministic assembly: walk plans in INPUT order so the
        // benchmark-report collection and the ranking's tie-break baseline
        // do not depend on which concurrent task finished first. Build the
        // identity-free PlanOutcome list for the shared decision core
        // (`MigrationRanking`). The recipe then rehydrates branch identity
        // (UUIDs, which the pure core does not carry) by plan name.
        var benchmarkReports: [BenchmarkReport] = []
        benchmarkReports.reserveCapacity(input.plans.count)
        var branchesByPlan: [String: any BranchHandle] = [:]
        branchesByPlan.reserveCapacity(input.plans.count)
        var outcomes: [MigrationRanking.PlanOutcome] = []
        outcomes.reserveCapacity(input.plans.count)
        for plan in input.plans {
            guard let result = resultsByName[plan.name] else { continue }
            branchesByPlan[plan.name] = result.branch
            benchmarkReports.append(result.report)
            outcomes.append(MigrationRanking.PlanOutcome(
                name: plan.name,
                recallOverlap: result.report.recallOverlap,
                meanReciprocalRank: result.report.meanReciprocalRank,
                lost: result.lost))
        }

        // The C-13 gate, combined score, survivor ranking, and tie-break live
        // in `MigrationRanking.rank`.
        let ranked = MigrationRanking.rank(outcomes)

        // Rehydrate branch identity by name. Every name in `ranked` came from
        // `outcomes`, so the lookups resolve; compactMap is defensive.
        let rankings: [BranchRanking] = ranked.rankings.compactMap { r in
            guard let branch = resultsByName[r.name]?.branch else { return nil }
            return BranchRanking(
                branchID: branch.branchID,
                planName: r.name,
                recallOverlap: r.recallOverlap,
                meanReciprocalRank: r.meanReciprocalRank,
                combinedScore: r.combinedScore)
        }
        let disqualified: [DisqualifiedPlan] = ranked.disqualified.compactMap { d in
            guard let branch = resultsByName[d.name]?.branch else { return nil }
            return DisqualifiedPlan(
                branchID: branch.branchID,
                planName: d.name,
                lostConcepts: d.lostConcepts)
        }

        let comparison = MigrationComparisonReport(
            winnerBranchID: ranked.winner.flatMap { resultsByName[$0]?.branch.branchID },
            winnerPlanName: ranked.winner,
            rankings: rankings,
            disqualified: disqualified)

        // C-5 enforcement is server-side, at the source. A plan the C-13 gate
        // disqualified is marked on its branch with the typed reason. It is
        // not discarded: the branch keeps its rows and its marker until a
        // confirmed `confirmDiscard`. The GLK promote verb refuses a marked
        // branch, so a replayed disqualified id cannot be promoted. The report
        // above keeps the lost-concept detail.
        for d in disqualified {
            if let branch = resultsByName[d.planName]?.branch {
                try await branch.disqualify(reason: d.reason)
            }
        }

        // Emits cognitionkit.recipe.run "complete" with step count
        // input.plans.count. The return value is assembled before the emit, so
        // output is byte-identical whatever the monitoring state (C-Det).
        emitRecipeComplete(name: name, stepCount: input.plans.count, ts: startTs)

        return Output(
            benchmarkReports: benchmarkReports,
            comparisonReport: comparison,
            branchesByPlan: branchesByPlan)
    }
}
