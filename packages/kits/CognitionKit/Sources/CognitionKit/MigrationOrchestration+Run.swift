import Foundation

extension MigrationOrchestration {

    /// The disqualification reason text for a plan that lost `lostConcepts`.
    ///
    /// Shared by both ports so a disqualified branch carries byte-identical
    /// text. The format is `silentConceptLoss: lost <N> concept(s): <ids>`,
    /// with the ids joined by ", " in the order given.
    public static func disqualificationReason(lostConcepts: [String]) -> String {
        "silentConceptLoss: lost \(lostConcepts.count) concept(s): "
            + lostConcepts.joined(separator: ", ")
    }

    /// Run the migration-benchmark orchestration over `substrate`.
    ///
    /// Sequence, per plan in input order: derive a branch, capture each
    /// migratable origin entry (recording the minted id), benchmark the
    /// branch against the id-correlated corpus, compute the lost set.
    /// Then the shared `MigrationRanking.rank` applies the C-13 gate and
    /// ranks survivors. Finally each disqualified plan's branch is marked
    /// through `disqualifyBranch`. No branch is discarded here: discard is
    /// a separate, confirmed step.
    ///
    /// - Throws: `RecipeError.duplicatePlanName` if two plans share a
    ///   name; `RecipeError.insufficientBranches` if `plans` is empty.
    ///   These are the same guards `MigrationBenchmark.run` applies.
    public static func run(
        substrate: RecipeSubstrate,
        plans: [PlanInput],
        origin: [OriginEntry]
    ) throws -> CoreReport {
        guard !plans.isEmpty else {
            throw RecipeError.insufficientBranches(minimum: 1, provided: 0)
        }
        if let dup = MigrationRanking.firstDuplicate(plans.map(\.name)) {
            throw RecipeError.duplicatePlanName(dup)
        }

        // Partition the origin once. Migratable vs dropped does not depend on
        // the plan.
        var migratable: [OriginEntry] = []
        var dropped: [String] = []
        for entry in origin {
            if entry.content.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                dropped.append(entry.id)
            } else {
                migratable.append(entry)
            }
        }

        var planResults: [PlanResultCore] = []
        var outcomes: [MigrationRanking.PlanOutcome] = []
        for plan in plans {
            let branchID = substrate.deriveBranch(planName: plan.name)
            var corpus: [CorpusEntry] = []
            for entry in migratable {
                let mintedID = substrate.capture(
                    branchID: branchID,
                    content: entry.content,
                    room: plan.room,
                    latticeCode: plan.latticeCode,
                    embeddingModelID: plan.embeddingModelID,
                    sensitivity: plan.sensitivity)
                corpus.append(CorpusEntry(id: mintedID, content: entry.content))
            }
            let outcome = substrate.benchmark(branchID: branchID, corpus: corpus)
            let lost = MigrationRanking.lostConcepts(
                dropped: dropped, notFound: outcome.notFound)
            planResults.append(PlanResultCore(
                name: plan.name,
                branchID: branchID,
                recallOverlap: outcome.recallOverlap,
                meanReciprocalRank: outcome.meanReciprocalRank,
                lost: lost))
            outcomes.append(MigrationRanking.PlanOutcome(
                name: plan.name,
                recallOverlap: outcome.recallOverlap,
                meanReciprocalRank: outcome.meanReciprocalRank,
                lost: lost))
        }

        let ranked = MigrationRanking.rank(outcomes)

        // Mark each disqualified plan's branch, in `disqualified` order. Plan
        // names are unique (the duplicate guard above), so every disqualified
        // name has exactly one planResult. Survivors are never marked.
        let branchIDByName = Dictionary(
            uniqueKeysWithValues: planResults.map { ($0.name, $0.branchID) })
        for d in ranked.disqualified {
            guard let branchID = branchIDByName[d.name] else {
                preconditionFailure("disqualified plan \(d.name) has no planResult")
            }
            substrate.disqualifyBranch(branchID: branchID, reason: d.reason)
        }

        return CoreReport(
            planResults: planResults,
            rankings: ranked.rankings,
            disqualified: ranked.disqualified,
            winner: ranked.winner)
    }
}
