import Foundation
import GeniusLocusKit
import IntellectusLib
import LocusKit
import NeuronKit

extension MigrationBenchmark {
    /// Confirm promotion across a stateless boundary, by branch id.
    ///
    /// The handle-based `confirmPromotion(winnerPlanName:output:...)`
    /// (MigrationBenchmark+ConfirmPromotionByName.swift) is the in-process path. It holds the live `Output`. It enforces the C-5
    /// guard from the report it carries, and it also reads branch status before
    /// any write: a discarded winner is refused, a won or merged winner is
    /// refused, and a won or merged loser is refused. A
    /// stateless caller (the ARIA_MCP
    /// recipe surface) cannot keep the `Output` between the run call and the
    /// confirm call, which are separate `tools/call` invocations. It keeps
    /// only the ids the run report surfaced. This variant resolves each id to
    /// its live branch through the kit's retained registry
    /// (`GeniusLocusKit.branchHandle(for:)`) and performs the same
    /// promote-winner and discard-losers sequence.
    ///
    /// `now` is the caller's confirmation instant, separate from the benchmark
    /// run's input time. It is required and forwarded unchanged to
    /// `NeuronKit.promoteBranch` and to each losing branch's `discard(now:)`.
    ///
    /// C-5 across the boundary is enforced server-side. `run` marks every
    /// disqualified branch before returning. This confirm refuses a discarded
    /// branch, and the GLK promote guard refuses a marked one, so a
    /// disqualified winner is never promoted. No client-supplied claim
    /// participates. The verdict lives with the branches.
    ///
    /// `discardBranchIDs` collapses to its distinct ids. A duplicate id gives
    /// one outcome, not one per occurrence, and the outcomes are sorted by
    /// `uuidString`. The terminal-status refusal walks the same distinct ids in
    /// that same order.
    ///
    /// Every branch id in an error action text is rendered in lowercase
    /// hyphenated form (`id.uuidString.lowercased()`), matching `confirmDiscard`.
    ///
    /// - Throws:
    ///   - `RecipeError.silentConceptLoss` if `winnerBranchID` resolves to
    ///     a discarded branch, or to a branch the C-13 gate marked
    ///     disqualified. The GLK guard refuses the latter, and it stays
    ///     active and marked.
    ///   - `RecipeError.userConfirmationRequired` if `winnerBranchID` does
    ///     not resolve to a branch tracked by `kit`, or resolves to a
    ///     branch that already won or merged. Also if a discard id resolves to
    ///     a branch in status `won` or `merged`. The first such id in sorted
    ///     order is named. This refusal runs before the promote, so it takes
    ///     precedence over the disqualified-winner refusal above. Nothing is
    ///     promoted or discarded when it throws. Unknown, discarded and active
    ///     discard ids never throw here.
    public func confirmPromotion(
        winnerBranchID: BranchID,
        discardBranchIDs: [BranchID],
        estate: EstateHandle,
        kit: GeniusLocusKit,
        now: Date
    ) async throws -> [MigrationDiscardOutcome] {
        try await confirmPromotion(
            winnerBranchID: winnerBranchID, discardBranchIDs: discardBranchIDs,
            estate: estate, reads: kit, kit: kit, now: now)
    }

    /// The by-id confirmation with its branch lookups taken from `reads`; the
    /// public entry passes the GeniusLocusKit actor as both `reads` and `kit`.
    /// `kit` goes only to `promoteBranchHook`. Result and errors as the public
    /// entry.
    func confirmPromotion(
        winnerBranchID: BranchID,
        discardBranchIDs: [BranchID],
        estate: EstateHandle,
        reads: some RecipeEstateReads,
        kit: GeniusLocusKit,
        now: Date
    ) async throws -> [MigrationDiscardOutcome] {
        guard let winner = await reads.branchHandle(for: winnerBranchID) else {
            throw RecipeError.userConfirmationRequired(
                action: "promote unknown branch \(branchIDText(winnerBranchID))")
        }
        // C-5: a discarded branch is never promoted. A disqualified branch is
        // still active here, so the GLK promote guard refuses it below.
        switch winner.status {
        case .active:
            break
        case .discarded:
            throw RecipeError.silentConceptLoss(
                branchID: winnerBranchID, lostConcepts: [])
        case .won, .merged:
            throw RecipeError.userConfirmationRequired(
                action: "promote branch \(branchIDText(winnerBranchID)) in terminal status \(winner.status.rawValue)")
        }
        // Refuse a named loser in a terminal status before anything is written.
        // Won and merged branches are not releasable losers. The by-name form
        // refuses through the same helper, and `confirmDiscard` refuses the same
        // statuses. Unknown ids resolve to nothing and are skipped. The helper
        // walks the rest in sorted id order, so the named id is the first refused
        // one. Discarded and active losers pass; the discard pass below handles them.
        var losers: [any BranchHandle] = []
        for id in Set(discardBranchIDs) {
            if let loser = await reads.branchHandle(for: id) { losers.append(loser) }
        }
        try refuseTerminalLosers(losers)
        // Promote the winner; writes descend through the GLK branch verb. The
        // GLK guard refuses a marked (disqualified) branch, which maps to the
        // same C-5 error as a discarded one. The branch stays active and marked.
        // The lost set is not carried across this boundary, so it is empty.
        do {
            try await promoteBranchHook(winner, estate, kit, now)
        } catch GeniusLocusKitError.branchDisqualified {
            throw RecipeError.silentConceptLoss(
                branchID: winnerBranchID, lostConcepts: [])
        }
        // Discard the named losers. This call is the confirmation (I-4). The
        // refusal above has already checked every named id for `won` or
        // `merged`. Each distinct id gets one outcome: an unresolved id reports
        // `unknown`, the winner's id reports `winnerSkipped`, and a discarded id
        // reports `alreadyDiscarded`. The loop runs over a `Set`, so a duplicate
        // id spawns one task. Without the `Set`, a second task on the same branch
        // would race the first on `discard(now:)`. The `Set` iteration order is
        // unspecified; the sort below makes the returned order deterministic.
        return await withTaskGroup(of: MigrationDiscardOutcome.self) { group in
            for id in Set(discardBranchIDs) {
                group.addTask {
                    if id == winnerBranchID { return .init(branchID: id, status: .winnerSkipped) }
                    guard let branch = await reads.branchHandle(for: id) else { return .init(branchID: id, status: .unknown) }
                    if branch.status == .discarded { return .init(branchID: id, status: .alreadyDiscarded) }
                    do { try await branch.discard(now: now); return .init(branchID: id, status: branch.status == .discarded ? .discarded : .failed) }
                    catch { return .init(branchID: id, status: .failed) }
                }
            }
            var outcomes: [MigrationDiscardOutcome] = []
            for await outcome in group { outcomes.append(outcome) }
            return outcomes.sorted { $0.branchID.uuidString < $1.branchID.uuidString }
        }
    }
}
