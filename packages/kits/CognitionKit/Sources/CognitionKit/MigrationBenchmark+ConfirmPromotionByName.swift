import Foundation
import GeniusLocusKit
import IntellectusLib
import LocusKit
import NeuronKit

extension MigrationBenchmark {
    /// Confirm promotion of the winning plan's branch into the estate and
    /// discard the losing branches. This is the explicit human-gated
    /// second step (spec B-3) — `run` never promotes on its own.
    ///
    /// `now` is the caller's confirmation instant, separate from the benchmark
    /// run's input time. It is required and forwarded unchanged to
    /// `NeuronKit.promoteBranch` and to each losing branch's `discard(now:)`.
    ///
    /// - Throws:
    ///   - `RecipeError.silentConceptLoss` if `winnerPlanName` names a
    ///     plan the C-13 gate disqualified (spec C-5: a disqualified
    ///     plan is never promoted), if the winner's branch is discarded
    ///     (C-5: a discarded branch is never promoted), or if the GLK
    ///     promote guard refuses the branch as marked disqualified.
    ///   - `RecipeError.userConfirmationRequired` with the action
    ///     `promote unknown plan '<name>'` if `winnerPlanName` does not name
    ///     a branch in the output. The Rust by-name form also refuses with
    ///     `promote unknown branch <id>` when the coordinator does not hold
    ///     the plan's branch; Swift has no such case because `Output` holds
    ///     the live branch. Both by-id forms use that text.
    ///   - `RecipeError.userConfirmationRequired` with the action
    ///     `promote branch <id> in terminal status <status>` if the
    ///     winner's branch is won or merged. `<id>` is the lowercase UUID.
    ///   - `RecipeError.userConfirmationRequired` with the action
    ///     `discard branch <id> in terminal status <status>` if a loser (any
    ///     output branch other than the winner's) is won or merged. The first
    ///     such id in sorted `uuidString` order is named. The refusal runs
    ///     before the promote, so nothing is promoted or discarded when it
    ///     throws. A report-disqualified winner is refused first, with
    ///     `silentConceptLoss`, so it takes precedence over a terminal loser.
    ///     The by-id form differs: there the terminal-loser refusal runs first.
    public func confirmPromotion(
        winnerPlanName: String,
        output: Output,
        estate: EstateHandle,
        kit: GeniusLocusKit,
        now: Date
    ) async throws {
        // Guard: never promote a disqualified plan (C-5).
        if let dq = output.comparisonReport.disqualified.first(
            where: { $0.planName == winnerPlanName }) {
            throw RecipeError.silentConceptLoss(
                branchID: dq.branchID, lostConcepts: dq.lostConcepts)
        }
        guard let winner = output.branchesByPlan[winnerPlanName] else {
            throw RecipeError.userConfirmationRequired(
                action: "promote unknown plan '\(winnerPlanName)'")
        }
        // C-5, as in the by-id form: a discarded branch is never promoted, and
        // a won or merged branch has already left the active state. Each
        // refusal runs before the promote, so nothing is written when it throws.
        switch winner.status {
        case .active:
            break
        case .discarded:
            throw RecipeError.silentConceptLoss(
                branchID: winner.branchID, lostConcepts: [])
        case .won, .merged:
            throw RecipeError.userConfirmationRequired(
                action: "promote branch \(branchIDText(winner.branchID)) in terminal status \(winner.status.rawValue)")
        }
        // A named loser in a won or merged status refuses the whole call,
        // as the by-id form does. The check runs before the promote, so a refusal
        // leaves every branch's status unchanged.
        try refuseTerminalLosers(
            output.branchesByPlan
                .filter { $0.key != winnerPlanName }
                .map { $0.value })
        // Promote the winner into the parent estate (writes descend through
        // the GLK branch verb). The status switch above has already refused
        // any winner that is not active, so the GLK guard sees only active
        // branches. It refuses a branch marked disqualified outside this run's
        // report, and the catch maps that refusal to silentConceptLoss.
        do {
            try await promoteBranchHook(winner, estate, kit, now)
        } catch GeniusLocusKitError.branchDisqualified {
            throw RecipeError.silentConceptLoss(
                branchID: winner.branchID, lostConcepts: [])
        }
        // This call is the confirmation for discarding the other plans'
        // branches (I-4).
        for (planName, branch) in output.branchesByPlan
        where planName != winnerPlanName {
            try await branch.discard(now: now)
        }
    }
}
